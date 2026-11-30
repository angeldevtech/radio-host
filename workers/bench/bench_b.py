"""Fixed Radio cloning set and measurements shared by the three Bench B runners."""

import argparse
import hashlib
import importlib.metadata
import json
import math
import os
import platform
import re
import statistics
import subprocess
import sys
import tempfile
import threading
import time
from contextlib import contextmanager
from dataclasses import asdict, dataclass
from pathlib import Path

import numpy as np
import psutil
import pynvml
import soundfile as sf

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "preview"))
from run import DIALOGUES, GAP_MS, GPU_LOCK, ffmpeg, load_content, loudness, read_json, spoken_parts

PREVIEW = Path(__file__).resolve().parents[2] / "out/preview-v1"
OUTPUT = PREVIEW.parent / "tts-bench"
DIRECTED = {
    "en_h3": (
        "Oh, brilliant. They put the jingle on twice. Keep it down, though. "
        "I've got a surprise after this record.",
        "Oh, brilliant. They put the jingle on twice. [laughs] <whisper>Keep it down, though. "
        "I've got a surprise after this record.</whisper>",
    ),
    "es_h1": (
        "Dímelo, corillo. El ensayo se movió pa' las siete y media, hora de Perú. "
        "Bajito, mano. El bis todavía es sorpresa.",
        "[warm and clearly enunciated] Dímelo, corillo. El ensayo se movió pa' las siete y media, hora de Perú. "
        "[chuckles] <whisper>Bajito, mano. El bis todavía es sorpresa.</whisper>",
    ),
}


@dataclass(frozen=True)
class Reference:
    wav: Path
    text: str
    sha256: str


@dataclass(frozen=True)
class Take:
    host: str
    name: str
    segment_id: str | None
    turns: list
    native: bool = False


class InvalidAudio(RuntimeError):
    """An obvious audio failure eligible for one retry."""


def arguments(default_folder):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=OUTPUT / default_folder)
    parser.add_argument("--references", type=Path, help="JSON overrides keyed by host")
    selection = parser.add_mutually_exclusive_group()
    selection.add_argument("--smoke-only", action="store_true", help="Render two station IDs or probes")
    selection.add_argument("--retry-take", action="append", default=[], metavar="HOST/TAKE",
                           help="Render only these takes, once with the next seed after an obvious failure")
    return parser


def references(personas, overrides_path):
    overrides = read_json(overrides_path) if overrides_path else {}
    base = overrides_path.resolve().parent if overrides_path else PREVIEW
    if unknown := overrides.keys() - personas.keys():
        raise ValueError(f"Unknown reference hosts: {sorted(unknown)}")
    result = {}
    for host in personas:
        entries = overrides.get(host)
        if entries is None:
            folder = PREVIEW / host
            entries = [{"wav": folder / "ref.wav",
                        "text": (folder / "ref.txt").read_text(encoding="utf-8-sig")}]
        if isinstance(entries, dict):
            entries = [entries]
        if not entries:
            raise ValueError(f"Supply at least one reference for {host}")
        clips = []
        for entry in entries:
            wav = (base / entry["wav"]).resolve()
            transcript = entry["text"].strip()
            if not transcript or wav.suffix.lower() != ".wav":
                raise ValueError(f"Expected a WAV and transcript for {host}")
            with wav.open("rb") as file:
                checksum = hashlib.file_digest(file, "sha256").hexdigest()
            clips.append(Reference(wav, transcript, checksum))
        result[host] = clips
    return result


def fixed_takes(samples, dialogues, scope, native_dialogue, direction):
    selection = read_json(Path(__file__).resolve().parents[1] / "preview/selection.json")
    singles = {}
    for host, entries in samples.items():
        for (name, script), segment in zip(entries[1:], selection[host]["samples"], strict=True):
            if scope == "en-plus-es-ids" and host.startswith("es") and name != "station-id":
                continue
            singles[host, name] = Take(host, name, segment, [(host, script)])
    smoke = [singles.pop((host, "station-id")) for host in ("en_h3", "es_h1")]
    suite = list(singles.values())
    for station, turns in dialogues.items():
        if scope == "en-plus-es-ids" and station == "es":
            continue
        suite.append(Take(f"{station}-dialogue", "dialogue", DIALOGUES[station], turns))
        if native_dialogue:
            suite.append(Take(f"{station}-dialogue", "dialogue-native", DIALOGUES[station], turns, True))
    for host, (neutral, directed) in DIRECTED.items():
        if scope == "en-plus-es-ids" and host.startswith("es"):
            continue
        suite.append(Take(host, "expression-neutral", None, [(host, neutral)]))
        suite.append(Take(host, "expression-directed", None, [(host, directed if direction else neutral)]))
    return smoke, suite


@contextmanager
def gpu_lock():
    GPU_LOCK.parent.mkdir(parents=True, exist_ok=True)
    ownership = f"feat/tts-bench-b PID {os.getpid()} at {time.time_ns()}\n"
    next_notice = 0.0
    while True:
        try:
            with GPU_LOCK.open("x", encoding="utf-8") as file:
                file.write(ownership)
            break
        except FileExistsError:
            try:
                if time.time() - GPU_LOCK.stat().st_mtime > 3600:
                    GPU_LOCK.unlink()
                    continue
            except FileNotFoundError:
                continue
            if time.monotonic() >= next_notice:
                print(f"Waiting for {GPU_LOCK}", flush=True)
                next_notice = time.monotonic() + 15
            time.sleep(2)
    stop = threading.Event()

    def refresh():
        while not stop.wait(30):
            if GPU_LOCK.read_text(encoding="utf-8") != ownership:
                return
            os.utime(GPU_LOCK, None)

    heartbeat = threading.Thread(target=refresh, daemon=True)
    heartbeat.start()
    try:
        yield
    finally:
        stop.set()
        heartbeat.join()
        if GPU_LOCK.is_file() and GPU_LOCK.read_text(encoding="utf-8") == ownership:
            GPU_LOCK.unlink()


class Memory:
    """Sample GPU-wide VRAM (WDDM) and the benchmark process tree's RSS."""

    def __enter__(self):
        pynvml.nvmlInit()
        self.gpu = pynvml.nvmlDeviceGetHandleByIndex(0)
        self.process = psutil.Process()
        self.stop = threading.Event()
        self.lock = threading.Lock()
        self.run_peak = self.take_peak = (0, 0)
        self.baseline = self.sample()[0]
        self.thread = threading.Thread(target=self.poll, daemon=True)
        self.thread.start()
        return self

    def __exit__(self, *_):
        self.stop.set()
        self.thread.join()
        pynvml.nvmlShutdown()

    def sample(self):
        rss = 0
        for process in [self.process, *self.process.children(recursive=True)]:
            try:
                rss += process.memory_info().rss
            except (psutil.NoSuchProcess, psutil.AccessDenied):
                continue
        return pynvml.nvmlDeviceGetMemoryInfo(self.gpu).used, rss

    def poll(self):
        while not self.stop.is_set():
            self.update()
            self.stop.wait(0.2)

    def update(self, reset=False):
        with self.lock:
            values = self.sample()
            self.run_peak = tuple(map(max, self.run_peak, values))
            self.take_peak = values if reset else tuple(map(max, self.take_peak, values))
            return self.take_peak


def runtime_versions(packages):
    return {
        "python": platform.python_version(),
        "os": platform.platform(),
        "ffmpeg": subprocess.check_output(["ffmpeg", "-version"], text=True).splitlines()[0],
        **{package: importlib.metadata.version(package)
           for package in ("numpy", "soundfile", "psutil", "nvidia-ml-py", *packages)},
    }


def check_cuda(torch):
    if (torch.cuda.get_device_capability() != (12, 0)
            or "sm_120" not in torch.cuda.get_arch_list() or not torch.cuda.is_bf16_supported()):
        raise RuntimeError("CUDA wheel must support sm_120 and BF16")
    assert (torch.ones(1, device="cuda", dtype=torch.bfloat16) + 1).item() == 2


def rendered_audio(path, text):
    try:
        audio, rate = sf.read(path, dtype="float32", always_2d=True)
    except sf.LibsndfileError as error:
        raise InvalidAudio(f"Invalid WAV: {error}") from error
    if len(audio) == 0 or not np.isfinite(audio).all() or not audio.any():
        raise InvalidAudio("empty, silent or nonfinite waveform")
    seconds = len(audio) / rate
    words = sum(len(part.split()) for part in spoken_parts(text))
    if seconds < max(0.25, words / 9) or seconds > max(12, words * 1.5):
        raise InvalidAudio(f"duration {seconds:.2f}s outside bounds for {words} spoken words")
    return audio, rate


def listening_copy(raw, listen, rate, temporary):
    target = "loudnorm=I=-16:TP=-1:LRA=7"
    measured = loudness(ffmpeg("-i", str(raw), "-af", target + ":print_format=json", "-f", "null", "-"))
    if not math.isfinite(float(measured["input_i"])):
        raise InvalidAudio("no audio above the loudness gate")
    params = "".join(f":{opt}={measured[key]}" for opt, key in (
        ("measured_I", "input_i"), ("measured_TP", "input_tp"), ("measured_LRA", "input_lra"),
        ("measured_thresh", "input_thresh"), ("offset", "target_offset"),
    ))
    ffmpeg("-i", str(raw), "-af", target + params + ":linear=true",
           "-ar", str(rate), "-c:a", "pcm_s16le", str(listen))
    actual = loudness(ffmpeg("-i", str(listen), "-af", target + ":print_format=json", "-f", "null", "-"))
    if float(actual["input_tp"]) > -1:
        # Guard the ceiling against resampling and rounding after loudnorm.
        correction = float(actual["input_tp"]) + 1.05
        corrected = temporary / "corrected.wav"
        ffmpeg("-i", str(listen), "-af", f"volume=-{correction}dB", str(corrected))
        corrected.replace(listen)
        actual = loudness(ffmpeg("-i", str(listen), "-af", target + ":print_format=json",
                                 "-f", "null", "-"))
    opus = temporary / "clip.ogg"
    ffmpeg("-i", str(listen), "-ac", "1", "-ar", "48000", "-c:a", "libopus", "-b:a", "32k", str(opus))
    return actual, opus.stat().st_size, measured


def mib(bytes_used):
    return round(bytes_used / 1048576, 1)


def render_take(engine, take, refs, seed, memory, output, notes):
    memory.update(reset=True)
    folder = output / take.host
    folder.mkdir(exist_ok=True)
    wav, listen = (folder / f"{take.name}{suffix}.wav" for suffix in ("", "-listen"))
    gen_seconds = 0.0
    with tempfile.TemporaryDirectory(prefix=".take-", dir=output) as directory:
        temporary = Path(directory)
        if take.native:
            groups = [take.turns]
        else:
            groups = [[(host, line)] for host, script in take.turns
                      for line in (list(spoken_parts(script)) if take.name != "expression-directed"
                                   else [script])]
        parts = []
        for number, turns in enumerate(groups):
            path = temporary / f"part-{number}.wav"
            gen_seconds += engine.generate(turns, refs, seed, path)
            parts.append(rendered_audio(path, " ".join(text for _, text in turns)))
        audio, rate = parts[0]
        if len(parts) > 1:
            if any(sr != rate or frames.shape[1] != audio.shape[1] for frames, sr in parts):
                raise RuntimeError("Dialogue parts have different audio formats")
            gap = np.zeros((rate * GAP_MS // 1000, audio.shape[1]), dtype=np.float32)
            audio = np.concatenate([piece for frames, _ in parts for piece in (frames, gap)][:-1])
        if np.abs(audio).max() >= 1:
            notes.append("Raw PCM reached full scale")
        peak_vram, peak_ram = memory.update()
        raw = temporary / "raw.wav"
        normalized = temporary / "listen.wav"
        if len(parts) == 1:
            path.replace(raw)
        else:
            sf.write(raw, audio, rate, subtype="FLOAT")
        level, opus_bytes, raw_level = listening_copy(raw, normalized, rate, temporary)
        scan = ffmpeg("-i", str(normalized), "-af", "silencedetect=noise=-45dB:d=4", "-f", "null", "-")
        gaps = [
            dict(silence_start=float(start), silence_end=float(end), silence_duration=float(duration))
            for start, end, duration in re.findall(
                r"silence_start: ([0-9.]+).*?silence_end: ([0-9.]+) \| silence_duration: ([0-9.]+)",
                scan, flags=re.DOTALL,
            )
        ]
        raw.replace(wav)
        normalized.replace(listen)
    seconds = len(audio) / rate
    if float(raw_level["input_tp"]) >= 0:
        notes.append("Raw true peak reached or exceeded 0 dBTP")
    return dict(wav=str(wav), listen_wav=str(listen), sample_rate=rate, seconds=seconds,
                gen_seconds=gen_seconds, rtf=gen_seconds / seconds, peak_vram_mib=mib(peak_vram),
                peak_ram_mib=mib(peak_ram), lufs=float(level["input_i"]), dbtp=float(level["input_tp"]),
                raw_lufs=float(raw_level["input_i"]), raw_dbtp=float(raw_level["input_tp"]),
                opus_bytes_32k=opus_bytes, silence_below_minus45_db_over_4s=gaps)


def write_metrics(path, data, memory):
    vram, ram = memory.run_peak
    data.update(peak_vram_mib=mib(vram), peak_ram_mib=mib(ram))
    takes = [row for row in data["takes"] if row["rtf"] is not None]
    if takes:
        factors = sorted(row["rtf"] for row in takes)
        aggregate = sum(row["gen_seconds"] for row in takes) / sum(row["seconds"] for row in takes)
        data["summary"] = dict(
            rendered=len(takes), planned=data["planned"], first_take_pass=sum(row["retries"] == 0 for row in takes),
            mean_rtf=statistics.mean(factors), p95_rtf=factors[math.ceil(0.95 * len(factors)) - 1],
            aggregate_rtf=aggregate, render_hours_for_80_minutes=aggregate * 80 / 60,
        )
    temporary = path.with_suffix(".json.tmp")
    temporary.write_text(json.dumps(data, ensure_ascii=False, indent=2, default=str, allow_nan=False) + "\n",
                         encoding="utf-8")
    temporary.replace(path)


def run(args, engine, *, scope="both", native_dialogue=False, direction=False, min_ram_gib=8):
    personas, samples, dialogues = load_content()
    refs = references(personas, args.references)
    smoke, suite = fixed_takes(samples, dialogues, scope, native_dialogue, direction)
    takes = smoke if args.smoke_only else smoke + suite
    retry_set = set(args.retry_take)
    if retry_set:
        indexed = {f"{take.host}/{take.name}": take for take in takes}
        if unknown := retry_set - indexed.keys():
            raise ValueError(f"Unknown takes: {sorted(unknown)}")
        takes = [take for name, take in indexed.items() if name in retry_set]
    starting_attempt = int(bool(retry_set))
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    metrics_path = out / "metrics.json"
    if metrics_path.exists():
        raise SystemExit(f"Choose a new output folder. Existing metrics at {metrics_path}")
    data = dict(**engine.metadata, cold_load_s=None, planned=len(takes), takes=[],
                references={host: [asdict(clip) for clip in clips] for host, clips in refs.items()},
                memory_method="200 ms NVML GPU-wide VRAM and benchmark process-tree working set",
                status="loading")
    with gpu_lock(), Memory() as memory:
        batch_started = time.perf_counter()
        available = psutil.virtual_memory().available / (1024 ** 3)
        data["available_ram_gib_before_load"] = round(available, 2)
        data["baseline_vram_mib"] = mib(memory.baseline)
        data["runtime_versions"]["nvidia_driver"] = pynvml.nvmlSystemGetDriverVersion()
        data["gpu"] = pynvml.nvmlDeviceGetName(memory.gpu)
        print(f"{engine.metadata['model']} load with {available:.1f} GiB available RAM", flush=True)
        try:
            if available < min_ram_gib:
                raise RuntimeError(f"Need {min_ram_gib} GiB RAM before loading")
            started = time.perf_counter()
            engine.load()
            data["cold_load_s"] = time.perf_counter() - started
            data.update(engine.metadata)
            data["status"] = "rendering"
            write_metrics(metrics_path, data, memory)
            for take in takes:
                print(f"Rendering {take.host}/{take.name}", flush=True)
                row = dict(host=take.host, take=take.name, segment_id=take.segment_id,
                           text="\n".join(f"{host}: {text}" if len(take.turns) > 1 else text
                                          for host, text in take.turns))
                notes = []
                if take.name == "expression-directed" and not direction:
                    notes.append("Laugh and whisper controls unverified. Repeated neutral conditioning.")
                seed = personas[take.turns[0][0]]["voice"]["seed"]
                result = dict.fromkeys(("wav", "listen_wav", "sample_rate", "seconds", "gen_seconds",
                                        "rtf", "peak_vram_mib", "peak_ram_mib", "lufs", "dbtp", "opus_bytes_32k"))
                retries = starting_attempt
                started = time.perf_counter()
                for attempt in range(starting_attempt, 2):
                    try:
                        result = render_take(engine, take, refs, seed + attempt, memory, out, notes)
                        break
                    except InvalidAudio as error:
                        notes.append(f"Attempt {attempt + 1}: {error}")
                        retries = min(attempt + 1, 1)
                    except Exception as error:
                        notes.append(f"{type(error).__name__}: {error}")
                        break
                if (not retry_set and result["wav"] is None and take in smoke
                        and (scope == "both" or take.host.startswith("en"))):
                    data["status"] = "smoke failed"
                row.update(result, seed=seed + retries, retries=retries, notes=notes,
                           wall_seconds=time.perf_counter() - started)
                data["takes"].append(row)
                write_metrics(metrics_path, data, memory)
                print(f"{take.host}/{take.name}: {row['rtf']} RTF {notes}", flush=True)
                if take == smoke[-1] and data["status"] == "smoke failed":
                    return 1
            data["status"] = "complete" if all(row["wav"] for row in data["takes"]) else "partial"
        except BaseException as error:
            data.update(status="failed", error=f"{type(error).__name__}: {error}")
            raise
        finally:
            try:
                engine.close()
            finally:
                data["batch_wall_s"] = time.perf_counter() - batch_started
                write_metrics(metrics_path, data, memory)
    return int(data["status"] != "complete")
