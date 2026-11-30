# TTS benchmarks

## Bench A

VoxCPM2, Ming 0.5B and dots.tts SOAR run the [fixed listening set](../../docs/research/sota-tts.md#fixed-listening-set).
Use the pinned Hub downloads and CUDA 12.8 wheels in the
[setup guide](../../docs/research/sota-tts.md#setup-for-the-benchmark-run).
Download into the Hub cache by omitting `--local-dir weights` and setting
`HF_HOME=../radio-worktrees/.cache/hf`. Keep the pip/uv caches
on D: and use one environment per engine under
`../radio-worktrees/.bench-envs`.
Install `psutil` alongside the engine dependencies. For Ming, check out
`c88c023ea6ccc08fd1e7a1d289cb6246c21deff1` in the venv's `upstream` directory.
For dots.tts under WSL, use `/mnt/d` paths, Python 3.12 and Linux FFmpeg.

Use the engine's venv Python for each command and repeat with
`--mode ref-only` to test audio-only conditioning.

```text
python workers/bench/voxcpm2/run.py
python workers/bench/ming/run.py
python workers/bench/dots/run.py
```

All six hosts default to `./out/preview-v1/<host>/ref.wav`
and the adjacent `ref.txt`. Pass `--references hosts.json` to override one or
more hosts. Only use recordings approved for cloning. Paths are relative to
the manifest or absolute in the runtime's filesystem.

```json
{
  "en_h3": {"wav": "recordings/en-h3.wav", "text": "Exact spoken reference transcript."}
}
```

Each run uses one model load under the shared GPU lock, then writes native-rate
WAVs, 24 kHz mono listening WAVs (-16 LUFS, -1 dBTP target), and
`metrics.json` under `./out/tts-bench`.
Use `--out` for a fresh output folder with new reference recordings.
Metrics include input hashes, synchronized generation time including any
retry, peak PyTorch CUDA allocation, sampled process RSS, measured loudness
and 32 kbps Opus size. First takes include any lazy runtime initialization.

VoxCPM2 applies natural-language direction with isolated reference audio.
Ming uses an inline laugh in English. Its reference-only mode conditions on a
speaker embedding. SOAR's reference-only mode uses its speaker encoder.
Unsupported cue controls are recorded in the metrics.
