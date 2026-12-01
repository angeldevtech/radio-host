"""Benchmark VoxCPM2 continuation and isolated-reference cloning."""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from bench_a import main

MODEL = "OpenBMB/VoxCPM2"
REVISION = "7936080b41163874f38610f46f438e2c0757f9fd"


def load():
    from huggingface_hub import snapshot_download
    from voxcpm import VoxCPM

    weights = snapshot_download(MODEL, revision=REVISION, local_files_only=True)
    model = VoxCPM(weights, device="cuda", enable_denoiser=False, optimize=False)

    def synthesize(_host, line, ref, mode, direction):
        kwargs = {"reference_wav_path": ref["wav"]}
        note = None
        if direction:
            line = f"({direction}){line}"
            note = "Natural-language direction uses isolated-reference conditioning."
        elif mode == "continuation":
            kwargs.update(prompt_wav_path=ref["wav"], prompt_text=ref["text"])
        audio = model.generate(text=line, retry_badcase=False, **kwargs)
        return audio, model.tts_model.sample_rate, note

    return synthesize


if __name__ == "__main__":
    raise SystemExit(main(MODEL, REVISION, "voxcpm2", ("continuation", "ref-only"), 42,
                          load, ("voxcpm", "huggingface_hub")))
