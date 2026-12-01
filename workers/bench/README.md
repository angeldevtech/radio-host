# Local TTS benchmarks

## Bench B · Drama 3, MOSS-TTS, LongCat

Run from the Radio worktree. FFmpeg with libopus must be on PATH. Keep each
model's source, runtime and venv in its own directory under
`..\radio-worktrees\.bench-envs`. Put `HF_HOME`, pip and uv
caches, and temporary download files under
`..\radio-worktrees\.cache`. Keep the GPU lock available
for the runner. It waits for the previous job and holds the lock from the RAM
check through model shutdown.

The runner reads the six `ref.wav` and `ref.txt` pairs under
`.\out\preview-v1`. Pass `--references refs.json`
to override individual hosts. Paths in the JSON are relative to that file.
Only use original synthetic recordings or recordings supplied with the speaker's
consent.

```json
{
  "en_h3": {"wav": "reference.wav", "text": "The exact words in the clip."}
}
```

Drama also accepts an array of pairs for a host and labels each pair with
the same speaker tag. MOSS and LongCat use the first clip per host. During
normal runs, the first two clips are short station IDs in English and Spanish.
`--smoke-only` limits the run to those two IDs. Use a fresh `--out` directory
for a repeat or a variant. The default roots are under
`.\out\tts-bench`.
For an obvious failure found while reviewing the audio, pass
`--retry-take es_h1/station-id` with a fresh `--out` folder. The runner
uses the next seed once and records it as a retry.

### Fish Drama 3

Follow the [v0.2.1 install guide](https://github.com/0xE2E/drama-3-windows/blob/v0.2.1/docs/public/INSTALL.md).
Use the tag's Python source and Windows x64 archive (both from v0.2.1),
PyTorch 2.13.0+cu132 and the pinned Fish Speech source from the bootstrap
script. Install `nvidia-ml-py` in the venv. Download `model/*` and
`codec/*` from the [pinned GGUF revision](https://huggingface.co/0xE2E/Drama-3-Windows-GGUF/tree/3317256d7c62e2bf5004178823395785f830ad94).
The port checks the model and codec hashes against those manifests during
startup. The model uses Q4_K experts and a Q8_0 backbone. Start with 12 GPU
expert layers. The native-dialogue takes feed one tagged reference per host
to the port's underlying prompt builder. The other dialogue takes use
separately generated speaker turns and a 320 ms gap.
The expression takes use [Drama's point and scoped tags](https://arxiv.org/html/2610.18010v1#A3).

```powershell
$Bench = '..\radio-worktrees\.bench-envs'
& "$Bench\drama3\.venv\Scripts\python.exe" -B workers/bench/drama3/run.py `
  --weights "$Bench\drama3\weights" --gpu-layers 12
```

### MOSS-TTS 8B v1.5

The [official llama.cpp pipeline](https://github.com/OpenMOSS/MOSS-TTS/tree/main/moss_tts_delay/llama_cpp)
publishes its standard 8B GGUF for the earlier checkpoint. For v1.5, use
the [Windows CUDA build of openmoss v0.3.0](https://github.com/pwilkin/openmoss/releases/tag/v0.3.0)
and both files from the [pinned Q8_0 conversion](https://huggingface.co/smcleod/MOSS-TTS-v1.5-GGUF/tree/56eb386ffa40eff94265c1e00f4eabc80f9ca9bd).
Compare archive SHA-256 against the GitHub release asset digest and
checkpoint SHA-256 against the Hugging Face LFS metadata. Keep the pair
side by side. Create a venv with Python 3.13, NumPy, SoundFile, psutil
and nvidia-ml-py.

The runner starts a loopback-only inference process with the bundled
libraries and shuts it down when the set finishes. WAV conditioning is
the default for this checkpoint. Pass `--continuation` to test WAV plus
transcript. The upstream implementation warns that the 32-codebook
model can lose text adherence with this mode. The expression comparison
uses neutral conditioning because the runtime's laugh and whisper controls
are unverified.

```powershell
& "$Bench\moss\.venv\Scripts\python.exe" -B workers/bench/moss/run.py `
  --server "$Bench\moss\moss-tts-server.exe" `
  --weights "$Bench\moss\weights\moss-tts-v1.5-q8_0.gguf"
```

### LongCat-AudioDiT-3.5B

Use the [pinned upstream checkout](https://github.com/meituan-longcat/LongCat-AudioDiT/tree/183bddedf1fd106431f0a36cf45f7be2d9b6d751)
and its [pinned official checkpoint](https://huggingface.co/meituan-longcat/LongCat-AudioDiT-3.5B/tree/5d3e6dc007872d756c3a69b44951598d7d9bdf6d).
Use the upstream requirements with PyTorch and torchaudio 2.8.0+cu128,
Transformers 5.3.0, psutil, sentencepiece, and nvidia-ml-py. Fetch the
[UMT5 tokenizer files](https://huggingface.co/google/umt5-base/tree/0de9394d54f8975e71838d309de1cb496c894ab9)
without the UMT5 weights. The runner loads the 3.5B checkpoint with
BF16 weights and uses the upstream FP16 VAE. It runs the full English
set and the three Spanish station IDs.

```powershell
& "$Bench\longcat\.venv\Scripts\python.exe" -B workers/bench/longcat/run.py `
  --checkout "$Bench\longcat\src" --weights "$Bench\longcat\weights" `
  --tokenizer "$Bench\longcat\tokenizer"
```

### Measurements

- Each model folder has `metrics.json`, native-rate WAVs and listening copies
  targeting −16 LUFS with a −1 dBTP ceiling. Loudness and true peak fields
  measure the finished listening copy. Raw readings are also stored.
- Opus size measures a temporary 32 kbps VBR mono encode of that copy.
- Under Windows WDDM, VRAM is GPU-wide and includes the desktop. RAM is
  benchmark process-tree working set. Both peaks are sampled every 200 ms.
  The per-model metrics also record GPU baseline and available RAM at load.
- Cold load is elapsed time from runtime initialization to readiness.
  RTF divides synthesis seconds by native audio seconds. The monthly
  projection uses aggregate RTF for 80 minutes and excludes cold load,
  post-processing and failed attempts. P95 uses nearest rank.
- The runner retries once for obvious audio failures such as silence,
  a frame-limit stop or implausible duration. A duration check can miss
  wrong words or subtle truncation. Those require transcription or listening.
  The metrics also record intervals of at least four seconds below −45 dB
  in the listening copy so a reviewer can locate extended gaps.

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

The native VoxCPM2 environment used `voxcpm==2.0.3 --no-deps` with
`transformers==4.57.6`, `huggingface_hub`, `librosa`, `soundfile`,
`pydantic`, `safetensors`, `einops`, `psutil`, and `tqdm` on top of
CUDA PyTorch and torchaudio. The benchmark uses eager inference with the
optional denoiser and text normalization disabled.

The Windows SOAR run used `dots.tts==0.3.1` with its dependencies except
Gradio and WeTextProcessing. Pynini, required by WeTextProcessing, has no
usable Windows wheel. In the benchmark venv's `dots_tts/utils/text.py`,
the two `tn.*.normalizer` imports were moved into their respective
`get_*_text_normalizer` functions and those functions' return annotations
were removed. The fixed set uses the upstream default of normalization
disabled. The full dependency set can be installed under WSL.

Use the engine's venv Python for each command. `--mode ref-only` tests
audio-only conditioning and `--mode both` runs both modes with one model load.

```text
python workers/bench/voxcpm2/run.py
python workers/bench/ming/run.py
python workers/bench/dots/run.py
```

All six hosts default to `./out/preview-v1/<host>/ref.wav`
and the adjacent `ref.txt`. Pass `--references hosts.json` to override one or
more hosts. Only use recordings approved for cloning. WAV paths can be
relative to the manifest or absolute. WSL also accepts Windows drive paths
in the manifest when those drives are mounted under `/mnt`.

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
With `--mode both`, both reports record the same model load.

VoxCPM2 applies natural-language direction with isolated reference audio.
Ming uses an inline laugh in English. Its reference-only mode conditions on a
speaker embedding. SOAR's reference-only mode uses its speaker encoder.
Unsupported cue controls are recorded in the metrics.

## Blind listening page

`python workers/bench/listen.py` writes `out/tts-bench/listen.html` from every
`metrics.json` plus the Qwen v1 1.7B Base baseline. Engines are shuffled per
row; scores (1–5) and notes stay in the browser and export as JSON.
