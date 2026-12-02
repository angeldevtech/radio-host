# Render station clips

`radio render` runs MOSS-TTS 8B v1.5 Q8_0 with the CUDA build of openmoss v0.3.0
and the model and extras from the pinned benchmark revision. It starts a local
server on loopback on the first cache miss that needs synthesis, then keeps the
model loaded across clips. Use FFmpeg with the `libopus` encoder on PATH.
[Benchmark setup](../../workers/bench/README.md#moss-tts-8b-v15)

## Voice configuration

Create `out/voices.json` with one entry per persona. Paths are relative to the
config file or absolute. Use `text` for an inline transcript, or
`transcript_file` for UTF-8 text. `continuation` defaults to false and uses WAV
identity conditioning. When true, it sends the transcript as a continuation
prefix and asks openmoss to trim the corresponding reference audio.

For the Windows demo, run this in the main checkout after merge. The five
preview voices use the Qwen v1 placeholders.

```powershell
$assets = (Resolve-Path out).Path
$moss = (Resolve-Path ../radio-worktrees/.bench-envs/moss).Path
$refs = Join-Path $assets 'voice-refs/es_h1'
$ownerRef = (Get-Content (Join-Path $refs 'refs.json') -Raw | ConvertFrom-Json).es_h1
$ownerWav = Join-Path $refs $ownerRef.wav
$voices = @{ es_h1 = @{ wav = $ownerWav; text = $ownerRef.text } }
foreach ($hostId in 'es_h2', 'es_h3', 'en_h1', 'en_h2', 'en_h3') {
    $voices[$hostId] = @{
        wav = "preview-v1/$hostId/ref.wav"
        transcript_file = "preview-v1/$hostId/ref.txt"
        continuation = $true
    }
}
$voices | ConvertTo-Json -Depth 4 | Set-Content -Encoding utf8NoBOM out/voices.json

cargo run --release -p radio_cli -- render `
    --tracks library/dev_windows_main.json --playlist 'Playlist 001' `
    --include-generic-drafts `
    --server "$moss/moss-tts-server.exe" --weights "$moss/weights/moss-tts-v1.5-q8_0.gguf" `
    --legacy-takes "$assets/tts-reference-voice-moss" --json
```

Use `--station es` or `--station en` for one station. `--tracks` accepts comma-separated
or repeated keys or manifest paths. The demo command selects approved non-low
song clips and non-low generic drafts. Use `--include-drafts` to also allow
non-low song drafts, or `--segments` with a comma-separated list of IDs for a
smoke run. News is outside the demo scope.

The command waits up to `--gpu-wait-secs` for the shared GPU lock and memory
headroom. It checks for 14,500 MiB free by default. When other compute jobs are
idle and desktop VRAM use leaves less headroom, use `--aux-cpu` to run the codec
and audio embeddings on CPU. This requires 10,000 MiB free and can be slower.
The worker uses a Windows job object so an abrupt CLI exit releases its GPU
allocations. The lock expires after 60 minutes when abandoned.

## Audio and cache

The CLI expands `{station}`, strips unsupported delivery tags, inserts 300 ms of
silence for `[pause]`, and adds 320 ms between dialogue turns. MOSS has one
request per spoken piece. The renderer retries a failed synthesis once with a
different seed and rejects frame-limit, runaway, and suspected truncated takes.
The run logs the worker's stop details to `out/cache/moss.log`.

Rust reads 24 kHz mono WAV as f32 and resamples with rubato. FFmpeg runs two-pass
`loudnorm` towards −16 LUFS, then muxes 48 kHz mono Ogg Opus at 32 kbps VBR using
libopus and FFmpeg's pre-skip and granule handling. The JSON report measures
LUFS and true peak on the decoded Opus. An overshoot triggers re-encoding with
additional attenuation to keep the decoded peak at or below −1 dBTP.
Peak-limited clips can land below the integrated target.

The renderer publishes the hashed Ogg before atomically updating each segment's
entry in `out/cache/index.json`. Rerun the same command to resume. The legacy
import uses the exact reference WAV, segment ID and matching spoken script
before applying the same audio pipeline. Takes that require a newly inserted
pause are synthesized again. RTF is synthesis wall time divided by output
duration. Cached and imported takes have no new synthesis time.
[Cache format](../../docs/specs/storage.md#local-render-cache)
