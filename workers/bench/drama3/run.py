"""Fish Drama 3 via the v0.2.1 Windows hybrid runtime."""

import gc
import sys
from pathlib import Path
from time import perf_counter

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from bench_b import InvalidAudio, arguments, check_cuda, run, runtime_versions


class Drama:
    def __init__(self, args):
        self.args = args
        self.session = None
        self.metadata = dict(
            model="Fish Audio Drama 3",
            revision="3317256d7c62e2bf5004178823395785f830ad94",
            quant="Q4_K experts / Q8_0 backbone (publisher's mixed GGUF)",
            offload=f"Windows hybrid, {args.gpu_layers} GPU expert layers",
            runtime_versions={**runtime_versions(("torch", "fish-drama3-native")),
                              "windows_port": "e3c77e7912c546de136833ea361a12ab69830048",
                              "fish_speech": "1ff3c3ed2f80d3106a83909dd25b83129c3d816f"},
            reference_mode="WAV + transcript. Repeated clips share the same speaker tag.",
        )

    def load(self):
        import torch
        import numpy as np
        from fish_drama3.cli import reference_audio
        from fish_drama3.web_worker import Session

        check_cuda(torch)
        self.metadata["runtime_versions"]["cuda"] = torch.version.cuda

        class BenchmarkSession(Session):
            # The public synth wrapper accepts one paired reference. The pinned
            # generator accepts parallel transcript and codec-token lists.
            def voice_context(self, options):
                texts, codes, provenance = [], [], []
                for speaker, clip in self.references:
                    samples, details = reference_audio(clip.wav)
                    codes.append(torch.from_numpy(self.codec.encode(samples, self.threads).astype(np.int64)))
                    texts.append(f"<|speaker:{speaker}|> {clip.text}")
                    provenance.append(details)
                return texts, codes, provenance

        weights = self.args.weights.resolve()
        self.session = BenchmarkSession(dict(
            bundle=str(weights / "model"), codec=str(weights / "codec/codec.gguf"),
            gpu_expert_layers=self.args.gpu_layers, placement_mode="manual", threads=self.args.threads,
        ))
        self.session.load()
        self.metadata.update(placement=self.session.placement, model_load_s=self.session.load_seconds)

    def generate(self, turns, refs, seed, target):
        speakers = {host: index for index, host in enumerate(dict.fromkeys(host for host, _ in turns))}
        self.session.references = [(speaker, clip) for host, speaker in speakers.items() for clip in refs[host]]
        script = "\n".join(f"<|speaker:{speakers[host]}|> {text}" for host, text in turns)
        started = perf_counter()
        try:
            result = self.session.generate(dict(
                text=script, seed=seed, output=str(target), max_frames=1200 if len(turns) > 1 else 640,
            ))
        except RuntimeError as error:
            if str(error).startswith(("Frame limit reached", "Model returned no acoustic frames",
                                      "Invalid or out-of-range waveform")):
                raise InvalidAudio(str(error)) from error
            raise
        return result["metrics"].get("synthesis_seconds", perf_counter() - started)

    def close(self):
        if self.session is not None:
            import torch

            self.session.close()
            self.session = None
            gc.collect()
            torch.cuda.empty_cache()


if __name__ == "__main__":
    cli = arguments("drama3-q4k-q8")
    cli.add_argument("--weights", required=True, type=Path)
    cli.add_argument("--gpu-layers", default=12, type=int, choices=range(41))
    cli.add_argument("--threads", default=8, type=int)
    args = cli.parse_args()
    raise SystemExit(run(args, Drama(args), native_dialogue=True, direction=True, min_ram_gib=30))
