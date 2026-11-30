"""Render Radio's local Qwen listening preview with the installed Voices runtime."""
import argparse
from collections import defaultdict
from contextlib import contextmanager
from dataclasses import dataclass
import gc
import hashlib
from html import escape
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
from time import perf_counter
import wave

ROOT = Path(__file__).resolve().parents[2]
DEVELOPER = Path(__file__).resolve().parents[3]
GPU_LOCK = DEVELOPER / "radio-worktrees/.gpu.lock"
VOICE_DESIGN = "1.7B-VoiceDesign"
BASE_17 = "1.7B-Base"
MODELS = (VOICE_DESIGN, BASE_17, "0.6B-Base")
DIALOGUES = {
    "en": "seg_01M8MRMTPGCHWR8DQ283ASZ8CC",
    "es": "seg_01M8MRMTPGJMGTST8ZEM9FV782",
}
SAMPLE_RATE = 24_000
GAP_MS = 320
PAUSE = re.compile(r"\[\s*pause\s*\]", re.IGNORECASE)
TAG = re.compile(r"\[[^\[\]]+\]")
SENTENCE = re.compile(r"""[.!?]+[»”"’']*(?=\s+|$)""")


@dataclass
class Take:
    path: Path
    group: str
    variant: str
    text: str
    model: str
    seed: str
    seconds: float
    duration: float
    peak_mib: float | None
    lufs: float
    true_peak: float


def read_json(path):
    return json.loads(path.read_text(encoding="utf-8"))


@contextmanager
def gpu_lock():
    GPU_LOCK.parent.mkdir(parents=True, exist_ok=True)
    try:
        lock = GPU_LOCK.open("x", encoding="utf-8")
    except FileExistsError:
        raise SystemExit(f"GPU lock already held at {GPU_LOCK}. See docs/WORKFLOW.md.") from None
    try:
        with lock:
            lock.write(f"radio voice preview, PID {os.getpid()}\n")
        yield
    finally:
        GPU_LOCK.unlink()


def spoken_parts(text, breathing=False):
    for part in PAUSE.split(text):
        clean = " ".join(TAG.sub("", part).split())
        if not breathing:
            if clean:
                yield clean
            continue
        start = 0
        for boundary in SENTENCE.finditer(clean):
            yield clean[start:boundary.end()].strip()
            start = boundary.end()
        if clean[start:].strip():
            yield clean[start:].strip()


def load_content():
    content = ROOT / "content"
    selection = read_json(Path(__file__).with_name("selection.json"))
    personas = {key: read_json(content / "personas" / f"{key}.json") for key in selection}
    segments = {}
    for path in sorted((content / "generic").glob("*/*.json")):
        segments.update((item["id"], item) for item in read_json(path))
    for path in sorted((content / "songs").glob("*/*.json")):
        segments.update((item["id"], item) for item in read_json(path)["segments"])

    samples = {}
    for key, config in selection.items():
        samples[key] = [("reference", config["reference"])]
        for label, segment_id in zip(("station-id", "song", "bit"), config["samples"], strict=True):
            segment = segments[segment_id]
            if segment["persona"] != key or segment["confidence"] == "low":
                raise ValueError(f"Invalid sample {segment_id} for {key}")
            samples[key].append((label, segment["text"].replace("{station}", personas[key]["station"])))

    dialogues = {}
    for station, segment_id in DIALOGUES.items():
        segment = segments[segment_id]
        turns = [(turn["persona"], turn["text"]) for turn in segment["turns"]]
        hosts = {key for key in personas if personas[key]["station"] == station}
        if {key for key, _ in turns} != hosts or segment["confidence"] == "low":
            raise ValueError(f"Invalid dialogue {segment_id} for {station}")
        dialogues[station] = turns
    return personas, samples, dialogues


def ffmpeg(*args):
    result = subprocess.run(
        ["ffmpeg", "-nostdin", "-hide_banner", "-y", *args],
        capture_output=True, text=True, encoding="utf-8", errors="replace",
    )
    if result.returncode:
        raise RuntimeError(result.stderr)
    return result.stderr


def loudness(stderr):
    return json.loads(stderr[stderr.rindex("{"):stderr.rindex("}") + 1])


def normalize(source, output, slower=False):
    target = "loudnorm=I=-16:TP=-1.5:LRA=7"
    prefix = "atempo=0.9," if slower else ""
    measured = loudness(ffmpeg("-i", str(source), "-af", prefix + target + ":print_format=json",
                               "-f", "null", "-"))
    fields = {"I": "input_i", "TP": "input_tp", "LRA": "input_lra",
              "thresh": "input_thresh", "offset": "target_offset"}
    params = "".join(f":{'measured_' if name != 'offset' else ''}{name}={measured[key]}"
                     for name, key in fields.items())
    result = loudness(ffmpeg("-i", str(source), "-af",
                             prefix + target + params + ":linear=true:print_format=json",
                             "-ar", str(SAMPLE_RATE), "-ac", "1", "-c:a", "pcm_s16le", str(output)))
    return float(result["output_i"]), float(result["output_tp"])


class Preview:
    def __init__(self, out, temporary, alpha, prefer):
        self.out = out
        self.raw = temporary / "raw.wav"
        self.alpha = alpha
        self.personas, self.samples, self.dialogues = load_content()
        self.prefer = {key: prefer.get(key, BASE_17) for key in self.personas}
        self.takes = []
        self.references = {}
        self.loads = {}
        self.runtime = None

    def generate(self, turns, breathing):
        import numpy as np

        runtime = self.runtime
        torch = runtime.torch
        torch.cuda.synchronize()
        torch.cuda.reset_peak_memory_stats()
        parts = []
        started = perf_counter()
        for key, text in turns:
            persona = self.personas[key]
            voice = persona["voice"]
            asset = self.references[key] if self.model != VOICE_DESIGN else None
            for line in spoken_parts(text, breathing):
                chunks = []
                for audio, rate, _ in runtime.generate(
                    line, persona["station"], "clone" if asset else "design",
                    voice["design_prompt"], asset, {"seed": voice["seed"]},
                ):
                    audio = np.asarray(audio).reshape(-1)
                    if rate != SAMPLE_RATE or not len(audio) or not np.isfinite(audio).all():
                        raise ValueError(f"Invalid audio for {key}")
                    chunks.append(audio)
                if not chunks or runtime.last_generation_metadata["stop_reason"] in (
                    "token_limit", "context_limit",
                ):
                    raise ValueError(f"Empty or truncated generation for {key}")
                parts.append(np.concatenate(chunks))
        torch.cuda.synchronize()
        elapsed = perf_counter() - started
        peak = torch.cuda.max_memory_allocated() / (1024 * 1024)
        if not parts:
            raise ValueError("No speakable text")
        gap = np.zeros(SAMPLE_RATE * GAP_MS // 1000, dtype=np.float32)
        joined = [piece for part in parts for piece in (part, gap)][:-1]
        pcm = (np.clip(np.concatenate(joined), -1, 1) * 32767).astype("<i2")
        with wave.open(str(self.raw), "wb") as wav:
            wav.setparams((1, 2, SAMPLE_RATE, 0, "NONE", "not compressed"))
            wav.writeframes(pcm.tobytes())
        return elapsed, peak

    def save(self, group, variant, label, turns, metrics, slower=False):
        folder = self.out / group
        folder.mkdir(exist_ok=True)
        path = folder / ("ref.wav" if variant == "Reference" else f"{variant}-{label}.wav")
        path = path.with_name(path.name.replace(" ", "-"))
        lufs, true_peak = normalize(self.raw, path, slower)
        with wave.open(str(path), "rb") as wav:
            duration = wav.getnframes() / wav.getframerate()
        text = "\n".join(f"{key} · {line}" if len(turns) > 1 else line for key, line in turns)
        seeds = ", ".join(str(self.personas[key]["voice"]["seed"]) for key, _ in turns)
        seconds, peak = metrics
        take = Take(path.relative_to(self.out), group, variant, text, self.model, seeds,
                    seconds, duration, peak, lufs, true_peak)
        self.takes.append(take)
        print(f"{take.path}  {duration:.2f}s audio  {seconds:.2f}s generation", flush=True)
        return path

    def render(self, model):
        from runtime import Runtime, load_manifest

        self.model = model
        manifest = self.alpha / "experiments/phase-28/results" / f"{model}-manifest.json"
        print(f"Loading {model}", flush=True)
        started = perf_counter()
        self.runtime = Runtime(load_manifest(manifest))
        self.loads[model] = perf_counter() - started
        try:
            for key, entries in self.samples.items():
                if model == VOICE_DESIGN:
                    transcript = entries[0][1]
                    turns = [(key, transcript)]
                    path = self.save(key, "Reference", "ref", turns, self.generate(turns, False))
                    path.with_suffix(".txt").write_text(transcript + "\n", encoding="utf-8")
                    data = path.read_bytes()
                    self.references[key] = (data, hashlib.sha256(data).hexdigest(), transcript)
                for label, line in entries[1:]:
                    turns = [(key, line)]
                    self.save(key, model, label, turns, self.generate(turns, False))
                    if self.prefer[key] == model:
                        self.save(key, "Slower", label, turns, (0.0, None), slower=True)
                        breathing = self.generate(turns, True)
                        self.save(key, "Breathing", label, turns, breathing)
            if model == BASE_17:
                for station, turns in self.dialogues.items():
                    self.save(f"{station}-dialogue", "Dialogue", station, turns,
                              self.generate(turns, False))
        finally:
            torch = self.runtime.torch
            self.runtime = None
            gc.collect()
            torch.cuda.empty_cache()

    def write_reports(self, elapsed):
        headings = ("Reference", *MODELS, "Slower", "Breathing", "Dialogue")
        groups = defaultdict(lambda: defaultdict(list))
        for take in self.takes:
            groups[take.group][take.variant].append(take)

        html = [
            "<!doctype html>", '<html lang="en"><meta charset="utf-8">',
            '<meta name="viewport" content="width=device-width,initial-scale=1">',
            "<title>Radio voice preview</title>",
            "<style>body{font:1rem system-ui;max-width:55rem;margin:2rem auto;padding:0 1rem}"
            "audio{width:min(100%,24rem)}p{white-space:pre-line}section{margin:2rem 0}"
            "figcaption{margin:.5rem 0}</style>",
            "<h1>Radio voice preview</h1>",
        ]
        for group in sorted(groups, key=lambda key: (key.endswith("-dialogue"), key)):
            html.append(f"<section><h2>{escape(group)}</h2>")
            for variant in headings:
                if variant not in groups[group]:
                    continue
                entries = groups[group][variant]
                source = f" · {entries[0].model}" if variant in ("Slower", "Breathing") else ""
                html.append(f"<h3>{variant}{source}</h3>")
                for take in entries:
                    label = take.path.stem if variant == "Reference" else take.path.stem.removeprefix(variant + "-")
                    html.append(f'<figure><audio controls preload="none" aria-label="{escape(label)}" '
                                f'src="{escape(take.path.as_posix())}"></audio>'
                                f'<figcaption>{escape(label)}<p>{escape(take.text)}</p></figcaption></figure>')
            html.append("</section>")
        html.append("</html>")
        (self.out / "index.html").write_text("\n".join(html) + "\n", encoding="utf-8")

        rows = [
            "# Radio voice preview", "",
            f"{len(self.takes)} WAV files. Render wall time {elapsed:.1f} s including model loads, "
            "clone prompt preparation, and WAV processing. RTF divides generation time by final WAV duration.",
            "Peak VRAM is the PyTorch CUDA allocator peak. Slower takes reuse PCM and have no synthesis cost.",
            "", "| Model | Cold load (s) |", "| --- | ---: |",
            *(f"| {model} | {seconds:.2f} |" for model, seconds in self.loads.items()),
            "", "| Take | Model | Seed(s) | Generation (s) | RTF | Length (s) | Peak VRAM (MiB) | LUFS | dBTP | Bytes |",
            "| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
        ]
        for take in self.takes:
            rtf = f"{take.seconds / take.duration:.3f}" if take.seconds else "—"
            peak = f"{take.peak_mib:.0f}" if take.peak_mib is not None else "—"
            rows.append(f"| {take.path.as_posix()} | {take.model} | {take.seed} | {take.seconds:.2f} "
                        f"| {rtf} | {take.duration:.2f} | {peak} | {take.lufs:.1f} | {take.true_peak:.1f} "
                        f"| {(self.out / take.path).stat().st_size} |")
        (self.out / "report.md").write_text("\n".join(rows) + "\n", encoding="utf-8")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--prefer", action="append", default=[], metavar="HOST=MODEL",
                        help="Choose the source model for a host's slower and breathing takes.")
    args = parser.parse_args()
    prefer = {}
    for entry in args.prefer:
        key, _, model = entry.partition("=")
        if key not in read_json(Path(__file__).with_name("selection.json")) or model not in MODELS:
            parser.error(f"Invalid --prefer {entry!r}; choose a host and one of {', '.join(MODELS)}")
        prefer[key] = model

    alpha = Path(os.environ.get("ALPHA_WORKSPACE", DEVELOPER / "alpha")).resolve()
    voices = Path(os.environ.get("VOICES_WORKSPACE", DEVELOPER / "voices")).resolve()
    python = alpha / ".venv-qwen-tts/Scripts/python.exe"
    runtime_dir = voices / "workers/qwen_tts"
    if not python.is_file() or not (runtime_dir / "runtime.py").is_file() or not shutil.which("ffmpeg"):
        parser.error("The Alpha Qwen venv, Voices Qwen worker runtime, and ffmpeg are required.")
    if Path(sys.executable).resolve() != python.resolve():
        return subprocess.call([str(python), "-B", str(Path(__file__).resolve()), *sys.argv[1:]])

    sys.dont_write_bytecode = True
    sys.path.insert(0, str(runtime_dir))
    out = args.out.resolve()
    if any(out.is_relative_to(external) for external in (voices, alpha)):
        parser.error("Choose an output directory outside Voices and Alpha.")
    with gpu_lock(), tempfile.TemporaryDirectory(prefix="radio-voice-preview-") as temporary:
        out.mkdir(parents=True, exist_ok=True)
        preview = Preview(out, Path(temporary), alpha, prefer)
        started = perf_counter()
        for model in MODELS:
            preview.render(model)
        preview.write_reports(perf_counter() - started)
        print(f"{len(preview.takes)} takes · {out / 'index.html'}", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
