"""Benchmark dots.tts SOAR continuation and x-vector-only cloning."""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from bench_a import main

MODEL = "dots-studio/dots.tts-soar"
REVISION = "2f9b3e18d70d670d4c701da2dc55ded5755815ce"


def load():
    from dots_tts.runtime import DotsTtsRuntime
    from huggingface_hub import snapshot_download

    weights = snapshot_download(MODEL, revision=REVISION, local_files_only=True)
    model = DotsTtsRuntime.from_pretrained(weights, precision="bfloat16", optimize=False)

    def synthesize(host, line, ref, mode, direction):
        result = model.generate(
            text=line,
            prompt_audio_path=ref["wav"],
            prompt_text=ref["text"] if mode == "continuation" else None,
            language=host.split("_")[0],
            num_steps=10,
            guidance_scale=1.2,
        )
        note = "Laugh and whisper controls unverified. Neutral settings used." if direction else None
        return result["audio"].float().cpu().numpy(), result["sample_rate"], note

    return synthesize


if __name__ == "__main__":
    raise SystemExit(main(MODEL, REVISION, "dots-soar", ("continuation", "ref-only"), 42,
                          load, ("dots.tts", "transformers", "huggingface_hub")))
