"""MOSS-TTS 8B v1.5, Q8_0, via the CUDA moss-tts-server."""

import base64
import json
import socket
import subprocess
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from bench_b import InvalidAudio, arguments, run, runtime_versions


class Moss:
    def __init__(self, args):
        self.args = args
        self.process = self.log = None
        self.opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))
        layers = "all backbone layers on GPU" if args.gpu_layers == -1 else f"{args.gpu_layers} GPU layers"
        self.metadata = dict(
            model="MOSS-TTS 8B v1.5",
            revision="56eb386ffa40eff94265c1e00f4eabc80f9ca9bd",
            quant="Q8_0 backbone, original GGUF audio extras",
            offload=f"{layers}, audio and codec on "
                    f"{'CPU' if args.aux_cpu else 'GPU'}",
            runtime_versions={**runtime_versions(()), "openmoss": "v0.3.0"},
            reference_mode="WAV + transcript as continuation prefix" if args.continuation
                           else "WAV identity conditioning (upstream default for the 32-codebook model)",
        )

    def load(self):
        with socket.socket() as listener:
            listener.bind(("127.0.0.1", 0))
            port = listener.getsockname()[1]
        self.url = f"http://127.0.0.1:{port}"
        logfile = self.args.out.resolve() / "runtime.log"
        self.log = logfile.open("wb")
        command = [str(self.args.server.resolve()), "--model", str(self.args.weights.resolve()),
                   "--host", "127.0.0.1", "--port", str(port), "--no-webui",
                   "--n-gpu-layers", str(self.args.gpu_layers), "--n-ctx", "2048"]
        if self.args.aux_cpu:
            command.append("--aux-cpu")
        self.process = subprocess.Popen(command, stdout=self.log, stderr=self.log,
                                        creationflags=subprocess.CREATE_NO_WINDOW)
        deadline = time.monotonic() + 600
        while self.process.poll() is None and time.monotonic() < deadline:
            try:
                with self.opener.open(self.url + "/health", timeout=1) as response:
                    if response.read().strip() == b"ok":
                        return
            except (OSError, urllib.error.URLError):
                time.sleep(0.25)
        tail = "\n".join(logfile.read_text(encoding="utf-8", errors="replace").splitlines()[-16:])
        raise RuntimeError(f"MOSS server failed readiness (exit {self.process.poll()})\n{tail}")

    def generate(self, turns, refs, seed, target):
        host, text = turns[0]
        clip = refs[host][0]
        if self.args.continuation:
            text = f"{clip.text} {text}"
        options = dict(text=text, reference_wav_b64=base64.b64encode(clip.wav.read_bytes()).decode("ascii"),
                       seed=seed, continuation_prefix=self.args.continuation, max_new_tokens=512)
        request = urllib.request.Request(self.url + "/tts", json.dumps(options).encode(),
                                         {"Content-Type": "application/json"})
        started = time.perf_counter()
        try:
            with self.opener.open(request, timeout=180) as response:
                target.write_bytes(response.read())
                if int(response.headers.get("X-MOSS-Audio-Frames", "0")) >= options["max_new_tokens"] - 32:
                    raise InvalidAudio("MOSS approached its frame limit")
        except urllib.error.HTTPError as error:
            raise RuntimeError(f"MOSS {error.code}: {error.read().decode(errors='replace')}") from error
        return time.perf_counter() - started

    def close(self):
        if self.process is not None and self.process.poll() is None:
            self.process.terminate()
            self.process.wait(timeout=15)
        if self.log is not None:
            self.log.close()


if __name__ == "__main__":
    cli = arguments("moss-v1.5-q8")
    cli.add_argument("--server", required=True, type=Path)
    cli.add_argument("--weights", required=True, type=Path)
    cli.add_argument("--gpu-layers", default=-1, type=int)
    cli.add_argument("--aux-cpu", action="store_true")
    cli.add_argument("--continuation", action="store_true", help="Try WAV + transcript continuation")
    args = cli.parse_args()
    raise SystemExit(run(args, Moss(args), min_ram_gib=20))
