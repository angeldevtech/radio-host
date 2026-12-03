"""Coordinate Radio's validated corrections and SHINO's tag exporter and writer."""

import argparse
import contextlib
import ctypes
import json
import msvcrt
import os
import shutil
import subprocess
import sys
import tempfile
import time
from ctypes import wintypes
from datetime import UTC, datetime
from pathlib import Path

from shino.config import get_settings
from shino.integrations.mutagen_tags import read_ogg_opus_tags
from shino.metadata_cli import read_json, write_json

RADIO = Path(__file__).resolve().parents[1]
DEFAULT_WORK = Path("data/metadata-v1")


@contextlib.contextmanager
def write_lock(work):
    # The persistent lock name avoids deleting a lock another process just opened.
    with (work / ".radio-tag-corrections.lock").open("a+b") as lock:
        lock.seek(0)
        try:
            msvcrt.locking(lock.fileno(), msvcrt.LK_NBLCK, 1)
        except OSError as error:
            raise RuntimeError(
                "Another Radio correction write holds the lock"
            ) from error
        try:
            yield
        finally:
            msvcrt.locking(lock.fileno(), msvcrt.LK_UNLCK, 1)


def check_jobs(*workspaces):
    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
    kernel.OpenProcess.restype = wintypes.HANDLE
    kernel.WaitForSingleObject.argtypes = [wintypes.HANDLE, wintypes.DWORD]
    kernel.WaitForSingleObject.restype = wintypes.DWORD
    kernel.CloseHandle.argtypes = [wintypes.HANDLE]
    for work in set(workspaces):
        for path in sorted(work.glob("*.pid")):
            pid = int(path.read_text(encoding="utf-8-sig").strip())
            if not 0 < pid < 2**32:
                raise ValueError(f"Invalid process ID in {path}")
            handle = kernel.OpenProcess(0x00100000, False, pid)  # SYNCHRONIZE
            if handle:
                try:
                    if kernel.WaitForSingleObject(handle, 0) != 0:  # WAIT_OBJECT_0
                        raise RuntimeError(
                            f"SHINO job is active per {path} (PID {pid})"
                        )
                finally:
                    kernel.CloseHandle(handle)
            elif (
                ctypes.get_last_error() != 87
            ):  # ERROR_INVALID_PARAMETER for a stale PID
                raise RuntimeError(f"Cannot verify SHINO job in {path} (PID {pid})")


def load_batches(file, stage, counts):
    files = (
        [file] if file else sorted((RADIO / "content/tag-corrections").glob("*.json"))
    )
    if not files:
        return {}
    content = stage / "validation"
    batches = content / "tag-corrections"
    batches.mkdir(parents=True)
    snapshots = [
        Path(shutil.copyfile(path, batches / f"{i}.json"))
        for i, path in enumerate(files)
    ]
    result = subprocess.run(
        ["cargo", "run", "--quiet", "-p", "radio_cli", "--", "validate", str(content)],
        cwd=RADIO,
        stdout=subprocess.PIPE,
    )
    if result.returncode:
        sys.stderr.buffer.write(result.stdout)
        raise ValueError("Radio validation rejected the selected correction batches")
    proposals = {}
    for snapshot in snapshots:
        for entry in read_json(snapshot):
            if entry["confidence"] == "low":
                counts["low_confidence"] += 1
                continue
            tags = proposals.setdefault(entry["youtube_id"], {})
            for tag, values in entry["set"].items():
                tags["DATE" if tag == "YEAR" else tag] = values
    return proposals


def merge(proposals, overrides, force, report):
    accepted = {}
    for video_id, tags in proposals.items():
        manual = overrides.get(video_id, {})
        review = report["tracks"].setdefault(video_id, {"overrides": {}, "files": []})
        for tag, new in tags.items():
            old = manual.get(tag)
            conflict = tag in manual and old != new
            status = (
                "conflicting" if conflict else "unchanged" if old == new else "changed"
            )
            if force and conflict:
                status = "forced"
            report["counts"][status] += 1
            review["overrides"][tag] = {"old": old, "new": new, "status": status}
            if conflict and not force:
                continue
            overrides.setdefault(video_id, {})[tag] = new
            accepted.setdefault(video_id, {})[tag] = new
    return accepted


def patch_plan(plan, accepted, root, report):
    by_id = {track["youtube_id"]: track for track in plan["tracks"]}
    patches = []
    for video_id, tags in accepted.items():
        track = by_id.get(video_id)
        review = report["tracks"][video_id]
        if not track or not track["files"]:
            report["counts"]["no_local_files"] += 1
            review["status"] = "no_local_files"
            continue
        files = []
        for file in track["files"]:
            path = (root / file["path"]).resolve()
            if not path.is_relative_to(root) or path.suffix.lower() != ".opus":
                raise ValueError(
                    f"Expected an Ogg Opus path within the library: {path}"
                )
            comments = read_ogg_opus_tags(path)
            new = {
                tag: values
                for tag, values in tags.items()
                if comments.get(tag) != values
            }
            diff = {
                tag: {"old": comments.get(tag), "new": values}
                for tag, values in new.items()
            }
            if not diff:
                status = "unchanged"
            elif track["tag_status"] != "ready" or any(
                file["comments"].get(tag) != values for tag, values in new.items()
            ):
                status = "needs_review"
            elif time.time() - path.stat().st_mtime < 180:
                status = "recently_modified"
            else:
                status = "pending"
                files.append({"path": file["path"], "comments": new})
            review["files"].append(
                {"path": file["path"], "status": status, "diff": diff}
            )
            report["counts"][f"files_{status}"] += 1
        if files:
            patches.append(
                {"youtube_id": video_id, "tag_status": "ready", "files": files}
            )
    return patches


def apply(args, work, root, report):
    # Use the real workspace as export input so SHINO retains its relative
    # analysis and artwork references. Only the staged output sees proposed tags.
    with tempfile.TemporaryDirectory(dir=work if args.write else None) as scratch:
        stage = Path(scratch)
        proposals = load_batches(args.file, stage, report["counts"])
        overrides_path = work / "overrides.json"
        original = overrides_path.read_bytes() if overrides_path.exists() else None
        overrides = json.loads(original) if original is not None else {}
        accepted = merge(proposals, overrides, args.force, report)
        if not accepted:
            return
        staged_overrides = stage / "overrides.json"
        write_json(staged_overrides, overrides)
        subprocess.run(
            [
                sys.executable,
                "-X",
                "utf8",
                "-m",
                "shino.metadata_cli",
                "--work",
                str(work),
                "export",
                "--overrides",
                str(staged_overrides),
                "--output",
                str(stage),
            ],
            check=True,
            env={**os.environ, "MUSIC_LIBRARY_ROOT": str(root)},
            stdout=sys.stderr,
        )
        plan_path = stage / "tag-plan.json"
        plan = read_json(plan_path)
        patches = patch_plan(plan, accepted, root, report)
        if not args.write:
            return
        check_jobs(work, DEFAULT_WORK.resolve())
        current = overrides_path.read_bytes() if overrides_path.exists() else None
        if current != original:
            raise RuntimeError("SHINO overrides changed during export. Run again.")
        if report["counts"]["changed"] or report["counts"]["forced"]:
            if original is not None:
                stamp = datetime.now(UTC).strftime("%Y%m%dT%H%M%S.%fZ")
                backup = work / f"overrides.{stamp}.bak.json"
                with backup.open("xb") as handle:
                    handle.write(original)
                report["backup"] = str(backup)
            write_json(overrides_path, overrides)
        os.replace(plan_path, work / "tag-plan.json")
        try:
            os.replace(stage / "review.csv", work / "review.csv")
        except PermissionError:
            print("review.csv is locked. tag-plan.json was refreshed.", file=sys.stderr)
        if not patches:
            return
        write_json(plan_path, {"tracks": patches})
        command = [
            sys.executable,
            "-X",
            "utf8",
            "scripts/apply_tags.py",
            "--work",
            str(stage),
            "--root",
            str(root),
            "--patch",
            "--write",
        ]
        for track in patches:
            command.extend(("--id", track["youtube_id"]))
        check_jobs(work, DEFAULT_WORK.resolve())
        result = subprocess.run(command, stdout=sys.stderr)
        for review in report["tracks"].values():
            for file in review["files"]:
                if file["status"] != "pending":
                    continue
                current = read_ogg_opus_tags(root / file["path"])
                if all(
                    current.get(tag) == change["new"]
                    for tag, change in file["diff"].items()
                ):
                    file["status"] = "written"
                    report["counts"]["files_written"] += 1
                    report["counts"]["files_pending"] -= 1
        result.check_returncode()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("work", "root", "file"):
        parser.add_argument(f"--{name}", type=Path)
    for name in ("write", "force", "json"):
        parser.add_argument(f"--{name}", action="store_true")
    args = parser.parse_args()
    report = {
        "mode": "write" if args.write else "dry_run",
        "counts": dict.fromkeys(
            (
                "changed",
                "unchanged",
                "conflicting",
                "forced",
                "low_confidence",
                "no_local_files",
                "files_needs_review",
                "files_recently_modified",
                "files_unchanged",
                "files_pending",
                "files_written",
            ),
            0,
        ),
        "tracks": {},
        "backup": None,
    }
    status = 0
    try:
        settings = get_settings()
        work = (args.work or DEFAULT_WORK).resolve(strict=True)
        configured = settings.music_library_root.resolve()
        root = (args.root or configured).resolve(strict=True)
        if args.write and root != configured and work == DEFAULT_WORK.resolve():
            raise ValueError(
                "Use --work to select a separate workspace for a different root"
            )
        check_jobs(work, DEFAULT_WORK.resolve())
        guard = write_lock(work) if args.write else contextlib.nullcontext()
        with guard:
            apply(args, work, root, report)
        counts = report["counts"]
        if (
            counts["conflicting"]
            or counts["no_local_files"]
            or counts["files_needs_review"]
            or counts["files_recently_modified"]
            or (args.write and counts["files_pending"])
        ):
            status = 1
    except Exception as error:
        report["error"] = str(error)
        status = 2

    if args.json:
        print(json.dumps(report, indent=2, ensure_ascii=True))
    else:
        for video_id, track in report["tracks"].items():
            print(video_id, track.get("status", ""))
            for tag, change in track["overrides"].items():
                print(
                    f"  override {tag} [{change['status']}]: "
                    f"{change['old']!r} -> {change['new']!r}"
                )
            for file in track["files"]:
                print(f"  {file['path']} [{file['status']}]")
                for tag, change in file["diff"].items():
                    print(f"    {tag}: {change['old']!r} -> {change['new']!r}")
        if report["backup"]:
            print(f"Backup {report['backup']}")
        print(", ".join(f"{name}={count}" for name, count in report["counts"].items()))
        if "error" in report:
            print(report["error"], file=sys.stderr)
    return status


if __name__ == "__main__":
    raise SystemExit(main())
