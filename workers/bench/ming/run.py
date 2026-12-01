"""Benchmark Ming 0.5B continuation and speaker-embedding-only cloning."""
from pathlib import Path
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from bench_a import main

MODEL = "inclusionAI/Ming-3.0-tts-0.5B"
REVISION = "ffd36ab5764c39c7e5565dfed66a3aeeced58ab9"
CODE_REVISION = "c88c023ea6ccc08fd1e7a1d289cb6246c21deff1"


def load():
    upstream = Path(sys.prefix) / "upstream"
    actual = subprocess.check_output(["git", "-C", str(upstream), "rev-parse", "HEAD"],
                                     text=True).strip()
    if actual != CODE_REVISION:
        raise RuntimeError(f"Expected Ming runtime {CODE_REVISION}, got {actual}")
    sys.path.insert(0, str(upstream))

    from huggingface_hub import snapshot_download
    from ming_tts import MingTTS

    weights = snapshot_download(MODEL, revision=REVISION, local_files_only=True)
    model = MingTTS(weights, device="cuda:0", text_normalization=False)

    def synthesize(host, line, ref, mode, direction):
        english = host.startswith("en_")
        note = None
        if direction:
            if english:
                line = line.replace("twice.", "twice. [Laughter]")
                note = "English laughter tag applied. Scoped whisper and delight unverified."
            else:
                note = "Spanish laugh and scoped whisper controls unverified. Neutral settings used."
        audio = model.synthesize(
            task="TTS" if english else "MULTILINGUAL",
            language_id="English" if english else "Spanish",
            text=line,
            prompt_wav_path=ref["wav"],
            prompt_text=ref["text"] if mode == "continuation" else None,
            use_spk_emb=True,
            raw_text=True,
        )
        return audio.float().cpu().numpy(), model.sample_rate, note

    return synthesize


if __name__ == "__main__":
    raise SystemExit(main(MODEL, REVISION, "ming-0.5b", ("continuation", "ref-only"), 1895,
                          load, ("transformers", "onnxruntime", "huggingface_hub"),
                          upstream_revision=CODE_REVISION))
