"""Shared listening set, audio processing, and measurements for bench A."""

import argparse
from contextlib import contextmanager
from hashlib import sha256
from importlib import metadata
import json
import math
import os
from pathlib import Path, PureWindowsPath
import platform
import random
import sys
from threading import Event, Thread
from time import perf_counter, sleep, time

import numpy as np
import psutil
import soundfile as sf
import torch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "preview"))
import run as preview

DRIVE = Path("D:/") if os.name == "nt" else Path("/mnt/d")
DEV = Path(__file__).resolve().parents[3]
OUT = Path(__file__).resolve().parents[2] / "out"
WORKTREES = DEV / "radio-worktrees"
LOCK = WORKTREES / ".gpu.lock"
MIB = 1024 ** 2
EXPRESSION = {
    "en_h3": (
        "Oh, brilliant. They put the jingle on twice. Keep it down, though. "
        "I've got a surprise after this record.",
        "Give a short laugh after 'twice', then whisper from 'Keep it down' "
        "onwards with restrained delight.",
    ),
    "es_h1": (
        "Dímelo, corillo. El ensayo se movió pa' las siete y media, hora de Perú. "
        "Bajito, mano. El bis todavía es sorpresa.",
        "Start with a warm, clear news tease, chuckle briefly after 'Perú', "
        "then whisper conspiratorially from 'Bajito'.",
    ),
}


class InvalidAudio(ValueError):
    """Generation yielded unusable audio."""


@contextmanager
def gpu_lock():
    lock_value = f"feat/tts-bench-a PID {os.getpid()} at {time()}\n"
    announced = False
    while True:
        try:
            with LOCK.open("x", encoding="utf-8") as lock:
                lock.write(lock_value)
            break
        except FileExistsError:
            try:
                if time() - LOCK.stat().st_mtime > 3600:
                    LOCK.unlink()
                    continue
            except FileNotFoundError:
                continue
            if not announced:
                print(f"Waiting for {LOCK}", flush=True)
                announced = True
            sleep(5)
    try:
        yield
    finally:
        if LOCK.exists() and LOCK.read_text(encoding="utf-8") == lock_value:
            LOCK.unlink()


@contextmanager
def peak_rss():
    process = psutil.Process()
    peak = [process.memory_info().rss]
    stop = Event()

    def sample():
        while not stop.wait(0.025):
            peak[0] = max(peak[0], process.memory_info().rss)

    monitor = Thread(target=sample, daemon=True)
    monitor.start()
    try:
        yield peak
    finally:
        stop.set()
        monitor.join()
        peak[0] = max(peak[0], process.memory_info().rss)


def fixed_set():
    _, samples, dialogues = preview.load_content()
    selection = preview.read_json(Path(preview.__file__).with_name("selection.json"))
    for host, entries in samples.items():
        for (name, text), segment_id in zip(entries[1:], selection[host]["samples"], strict=True):
            yield host, name, segment_id, [(host, text)], None
    for station, turns in dialogues.items():
        turns = [(host, text.replace("{station}", station)) for host, text in turns]
        yield f"{station}-dialogue", "dialogue", preview.DIALOGUES[station], turns, None
    for host, (line, direction) in EXPRESSION.items():
        yield host, "neutral", None, [(host, line)], None
        yield host, "directed", None, [(host, line)], direction


def load_refs(manifest):
    selection = preview.read_json(Path(preview.__file__).with_name("selection.json"))
    overrides = preview.read_json(manifest) if manifest else {}
    unknown = overrides.keys() - selection.keys()
    if unknown:
        raise ValueError(f"Unknown hosts in --references: {sorted(unknown)}")
    refs = {}
    for host, config in selection.items():
        if host in overrides:
            entry = overrides[host]
            value = entry["wav"]
            windows = PureWindowsPath(value)
            if os.name != "nt" and windows.is_absolute() and len(windows.drive) == 2:
                value = Path("/mnt", windows.drive[0].lower(), *windows.parts[1:])
            path = (manifest.parent / value).resolve()
            transcript = entry["text"].strip()
            if not transcript:
                raise ValueError(f"Empty reference transcript for {host}")
        else:
            path = OUT / "preview-v1" / host / "ref.wav"
            transcript = path.with_suffix(".txt").read_text(encoding="utf-8").strip()
            if transcript != config["reference"]:
                raise ValueError(f"Preview transcript mismatch for {host}: {path}")
        refs[host] = {"wav": str(path), "text": transcript,
                      "sha256": sha256(path.read_bytes()).hexdigest(), "seconds": sf.info(path).duration}
    return refs


def seed_all(seed):
    random.seed(seed)
    np.random.seed(seed)
    torch.manual_seed(seed)


def obvious_failure(audio, rate, text):
    if not audio.size or not np.isfinite(audio).all():
        return "empty or non-finite samples"
    if np.max(np.abs(audio)) < 0.001:
        return "silence below -60 dBFS peak"
    if len(audio) / rate < max(0.2, len(text.split()) / 9):
        return "audio too short for the text (suspected truncation)"
    return None


def process_audio(path, listen_path):
    # Match preview's two-pass loudnorm and 24 kHz mono delivery.
    target = "loudnorm=I=-16:TP=-1:LRA=7"
    measure = ":print_format=json"
    raw = preview.loudness(preview.ffmpeg("-i", str(path), "-af", target + measure,
                                          "-f", "null", "-"))
    fields = {"I": "input_i", "TP": "input_tp", "LRA": "input_lra", "thresh": "input_thresh"}
    params = "".join(f":measured_{key}={raw[value]}" for key, value in fields.items())
    use_measured = all(math.isfinite(float(raw[key])) for key in (*fields.values(), "target_offset"))
    normalization = target
    if use_measured:
        normalization += params + f":offset={raw['target_offset']}:linear=true"
    preview.ffmpeg("-i", str(path), "-af", normalization, "-ar", str(preview.SAMPLE_RATE),
                   "-ac", "1", "-c:a", "pcm_s16le", str(listen_path))
    measured = preview.loudness(preview.ffmpeg("-i", str(listen_path), "-af", target + measure,
                                               "-f", "null", "-"))
    # Resampling after the limiter can introduce overshoot. Correct against the
    # measured listening copy, preserving the normalized audio's sample rate.
    overshoot = float(measured["input_tp"]) + 1
    if overshoot > 0:
        corrected = listen_path.with_suffix(".tmp.wav")
        preview.ffmpeg("-i", str(listen_path), "-af", f"volume=-{overshoot + 0.05}dB",
                       "-c:a", "pcm_s16le", str(corrected))
        corrected.replace(listen_path)
        measured = preview.loudness(preview.ffmpeg("-i", str(listen_path), "-af", target + measure,
                                                   "-f", "null", "-"))
    opus = listen_path.with_suffix(".ogg")
    try:
        preview.ffmpeg("-i", str(listen_path), "-ar", "48000", "-ac", "1",
                       "-c:a", "libopus", "-b:a", "32k", str(opus))
        size = opus.stat().st_size
    finally:
        opus.unlink(missing_ok=True)
    return raw, measured, size


def finite_float(value):
    parsed = float(value)
    return parsed if math.isfinite(parsed) else None


def artifact_path(path):
    if os.name != "nt" and path.is_relative_to(DRIVE):
        return "D:/" + path.relative_to(DRIVE).as_posix()
    return path.as_posix()


def render_take(synthesize, mode, refs, out, case, seed):
    host, name, segment_id, turns, direction = case
    rate = None
    parts, notes, used_seeds = [], [], []
    retries = 0
    torch.cuda.reset_peak_memory_stats()
    with peak_rss() as peak:
        started = perf_counter()
        for speaker, line in turns:
            for chunk in preview.spoken_parts(line):
                for attempt in range(2):
                    run_seed = seed + attempt
                    seed_all(run_seed)
                    audio, sample_rate, note = synthesize(
                        speaker, chunk, refs[speaker], mode, direction,
                    )
                    audio = np.asarray(audio, dtype=np.float32).reshape(-1)
                    failure = obvious_failure(audio, sample_rate, chunk)
                    if not failure:
                        break
                    notes.append(f"{speaker} attempt {attempt + 1}: {failure}")
                    retries += int(attempt == 0)
                if failure:
                    raise InvalidAudio(f"{host}/{name}: {failure} after one retry")
                if note and note not in notes:
                    notes.append(note)
                if rate is not None and rate != sample_rate:
                    raise ValueError(f"{host}/{name}: inconsistent native sample rate")
                rate = sample_rate
                parts.append(audio)
                used_seeds.append(run_seed)
        torch.cuda.synchronize()
        elapsed = perf_counter() - started
    vram = torch.cuda.max_memory_allocated() / MIB
    gap = np.zeros(rate * preview.GAP_MS // 1000, dtype=np.float32)
    joined = np.concatenate([piece for part in parts for piece in (part, gap)][:-1])
    folder = out / host
    folder.mkdir(exist_ok=True)
    path, listen_path = folder / f"{name}.wav", folder / f"{name}-listen.wav"
    # Float PCM preserves the native waveform, including samples above full scale.
    if np.any(np.abs(joined) >= 1):
        notes.append("native sample peak reaches or exceeds digital full scale")
    sf.write(path, joined, rate, subtype="FLOAT")
    raw, listen, opus = process_audio(path, listen_path)
    seconds = len(joined) / rate
    return {
        "host": host, "take": name, "segment_id": segment_id,
        "text": turns[0][1] if len(turns) == 1 else "\n".join(f"{key}: {line}" for key, line in turns),
        "wav": artifact_path(path), "listen_wav": artifact_path(listen_path), "sample_rate": rate,
        "seconds": seconds, "gen_seconds": elapsed, "rtf": elapsed / seconds,
        "peak_vram_mib": vram, "peak_ram_mib": peak[0] / MIB,
        "lufs": finite_float(listen["input_i"]), "dbtp": finite_float(listen["input_tp"]),
        "raw_lufs": finite_float(raw["input_i"]), "raw_dbtp": finite_float(raw["input_tp"]),
        "opus_bytes_32k": opus, "wav_bytes": path.stat().st_size,
        "seed": used_seeds[0] if len(set(used_seeds)) == 1 else used_seeds,
        "retries": retries, "notes": notes, "direction": direction,
    }


def render_set(synthesize, mode, refs, out, cases, seed, metadata, started):
    out.mkdir(parents=True, exist_ok=True)
    result = dict(metadata, mode=mode, takes=[], failures=[])
    mode_start = perf_counter()
    for case in cases:
        try:
            take = render_take(synthesize, mode, refs, out, case, seed)
        except InvalidAudio as error:
            result["failures"].append(str(error))
            print(error, flush=True)
        else:
            result["takes"].append(take)
            print(f"{take['host']}/{take['take']}: {take['rtf']:.3f} RTF", flush=True)
        result["mode_wall_seconds"] = perf_counter() - mode_start
        result["wall_seconds"] = perf_counter() - started
        (out / "metrics.json").write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n",
                                          encoding="utf-8")
    return bool(result["failures"])


def main(model, revision, slug, modes, seed, load, packages, **runtime):
    parser = argparse.ArgumentParser(description=f"Render the Radio clone benchmark with {model}.")
    parser.add_argument("--mode", choices=(*modes, "both"), default=modes[0])
    parser.add_argument("--references", type=Path, help="JSON map of host IDs to wav and text")
    parser.add_argument("--out", type=Path, help="Override the output directory")
    parser.add_argument("--seed", type=int, default=seed)
    args = parser.parse_args()
    refs = load_refs(args.references)
    cases = list(fixed_set())
    chosen = modes if args.mode == "both" else (args.mode,)
    if args.out and len(chosen) > 1:
        parser.error("Use a single mode when overriding --out.")

    with gpu_lock():
        print("Checking CUDA sm_120 and BF16", flush=True)
        assert torch.cuda.get_device_capability() == (12, 0)
        assert "sm_120" in torch.cuda.get_arch_list() and torch.cuda.is_bf16_supported()
        assert (torch.ones(1, device="cuda", dtype=torch.bfloat16) + 1).item() == 2
        torch.cuda.reset_peak_memory_stats()
        seed_all(args.seed)
        print(f"Loading {model} ({args.mode})", flush=True)
        started = perf_counter()
        with peak_rss() as load_ram:
            synthesize = load()
            torch.cuda.synchronize()
        loaded = perf_counter()
        versions = {package: metadata.version(package) for package in
                    ("torch", "torchaudio", "numpy", "soundfile", *packages)}
        common = {
            "model": model, "revision": revision,
            "runtime_versions": dict(versions, python=platform.python_version(),
                                     platform=platform.platform(), cuda=torch.version.cuda, **runtime),
            "cold_load_s": loaded - started, "load_peak_ram_mib": load_ram[0] / MIB,
            "load_peak_vram_mib": torch.cuda.max_memory_allocated() / MIB,
            "references": {host: dict(ref, wav=artifact_path(Path(ref["wav"])))
                           for host, ref in refs.items()},
        }
        print(f"{model} loaded in {common['cold_load_s']:.2f}s", flush=True)
        failed = False
        for mode in chosen:
            suffix = "" if mode == "continuation" else f"-{mode}"
            out = (args.out or OUT / "tts-bench" / (slug + suffix)).resolve()
            print(f"Rendering {mode} into {out}", flush=True)
            failed |= render_set(synthesize, mode, refs, out, cases, args.seed, common, started)
        del synthesize
        torch.cuda.empty_cache()
    return int(failed)
