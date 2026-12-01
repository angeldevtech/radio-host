"""LongCat AudioDiT 3.5B with upstream weights cast to BF16."""

import gc
import sys
import time
from pathlib import Path

import numpy as np
import soundfile as sf

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from bench_b import arguments, check_cuda, run, runtime_versions


class LongCat:
    def __init__(self, args):
        self.args = args
        self.model = None
        self.metadata = dict(
            model="LongCat-AudioDiT-3.5B",
            revision="5d3e6dc007872d756c3a69b44951598d7d9bdf6d",
            quant="BF16 transformer and text encoder, FP16 VAE",
            offload="GPU only",
            runtime_versions={**runtime_versions(("torch", "torchaudio", "transformers", "librosa")),
                              "audiodit": "183bddedf1fd106431f0a36cf45f7be2d9b6d751"},
            reference_mode="WAV + transcript continuation",
        )

    def load(self):
        import torch
        from audiodit import AudioDiTModel
        from transformers import AutoTokenizer
        from utils import approx_duration_from_text, load_audio, normalize_text

        self.torch = torch
        self.load_audio = load_audio
        self.normalize_text = normalize_text
        self.estimate = approx_duration_from_text
        check_cuda(torch)
        self.metadata["runtime_versions"]["cuda"] = torch.version.cuda
        self.tokenizer = AutoTokenizer.from_pretrained(self.args.tokenizer, local_files_only=True)
        self.model = AudioDiTModel.from_pretrained(self.args.weights, local_files_only=True)
        self.model.text_encoder.bfloat16()
        self.model.transformer.bfloat16()
        self.model.transformer.forward = torch.autocast("cuda", dtype=torch.bfloat16)(
            self.model.transformer.forward
        )
        self.model.vae.to_half()
        self.model.to("cuda").eval()
        torch.cuda.synchronize()

    def generate(self, turns, refs, seed, target):
        torch = self.torch
        host, text = turns[0]
        clip = refs[host][0]
        config = self.model.config
        rate, hop = config.sampling_rate, config.latent_hop
        started = time.perf_counter()
        torch.manual_seed(seed)
        prompt_wav = self.load_audio(str(clip.wav), rate).unsqueeze(0)
        prompt_frames = (prompt_wav.shape[-1] + hop - 1) // hop
        prompt_seconds = prompt_frames * hop / rate
        prompt_text = self.normalize_text(clip.text)
        text = self.normalize_text(text)
        seconds = self.estimate(text, max_duration=config.max_wav_duration - prompt_seconds)
        seconds *= np.clip(prompt_seconds / self.estimate(prompt_text), 1.0, 1.5)
        duration = min(int(seconds * rate // hop) + prompt_frames, int(config.max_wav_duration * rate // hop))
        inputs = self.tokenizer([f"{prompt_text} {text}"], padding="longest", return_tensors="pt")
        with torch.inference_mode():
            output = self.model(**inputs, prompt_audio=prompt_wav, duration=duration)
        wav = output.waveform.squeeze().float().cpu().numpy()
        sf.write(target, wav, rate, subtype="FLOAT")
        return time.perf_counter() - started

    def close(self):
        if self.model is not None:
            self.model = None
            gc.collect()
            self.torch.cuda.empty_cache()


if __name__ == "__main__":
    cli = arguments("longcat-bf16")
    cli.add_argument("--checkout", required=True, type=Path)
    cli.add_argument("--weights", required=True, type=Path)
    cli.add_argument("--tokenizer", required=True, type=Path)
    args = cli.parse_args()
    sys.path.insert(0, str(args.checkout.resolve()))
    raise SystemExit(run(args, LongCat(args), scope="en-plus-es-ids", min_ram_gib=20))
