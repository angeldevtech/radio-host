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
non-low song drafts and station-wide news, matching the demo package scope.
Use `--segments` with a comma-separated list of IDs to limit what is rendered.

The command waits up to `--gpu-wait-secs` for the shared GPU lock and memory
headroom. It checks for 14,350 MiB free by default (MOSS peaks at about 14,100 MiB). When other compute jobs are
idle and desktop VRAM use leaves less headroom, use `--aux-cpu` to run the codec
and audio embeddings on CPU. This requires 10,000 MiB free and can be slower.
The worker uses a Windows job object so an abrupt CLI exit releases its GPU
allocations. The lock expires after 60 minutes when abandoned.

## Audio and cache

The CLI expands `{station}`, rejects unresolved placeholders, strips
unsupported delivery tags, inserts 300 ms of
silence for `[pause]`, and adds 320 ms between dialogue turns. A standalone
ellipsis makes a silent beat with 250 ms on each adjoining side. Each MOSS
request caps generated frames according to script length and allows up to six
seconds of additional dead air. A dialogue piece that hits its cap retries at
1.5× and 2× the starting cap, up to 480 audio frames within the 512-step decoder
budget. Longer pieces can split at the existing chunk boundaries.

Duration checks use the clip's silence settings. A dialogue piece of up to
three words and 30 characters has an absolute 0.24–3.0 s window after trimming.
A failed short read retries with a different seed and reference conditioning
when available, and gives MOSS at least four codec frames before it can stop.
For an overrun, the renderer can keep an initial speech block that starts
within 700 ms and ends at a quiet gap of at least 220 ms. With
`radio render --asr-python <python>`, that cut must also transcribe to the
exact normalized script words in order in CPU Whisper. If both direct reads
fail, English and Spanish short reads can use a neutral sentence appended to
the request with the same voice. The renderer applies the same gap and
transcript checks before keeping the target words. For a phrase with multiple
speech blocks, the renderer can also trim quiet edges and compress quiet gaps
at 30 dB below speech, then verify the entire shortened read. The batch enables
cut verification when its ASR environment is available.

Longer reads may use the silence trimmer at 30 dB below speech to remove noisy
dead air. The renderer checks the duration bounds before assembling the audio.

A failed synthesis gets up to two retries with different seeds and cooler
sampling. On the last attempt, MOSS uses the same reference WAV without its
transcript, which can help when continuation repeats the reference text.
The run logs the worker's stop details to `out/cache/moss.log`. A failed
synthesis records the affected turn and retains the final rejected WAV when
MOSS returned one. Cut recovery and cap retries apply on cache misses under
the existing render key.

Dead air is removed first (see below). Rust then reads the 24 kHz mono audio as
f32 and resamples it with rubato. FFmpeg runs two-pass
`loudnorm` towards −16 LUFS, then muxes 48 kHz mono Ogg Opus at 32 kbps VBR using
libopus and FFmpeg's pre-skip and granule handling. The JSON report measures
LUFS and true peak on the decoded Opus. An overshoot triggers re-encoding with
additional attenuation to keep the decoded peak at or below −1 dBTP.
Before indexing new clips, inline QC checks the encoded result against the
text and the audio limits in [Hourly render batches](../../docs/WORKFLOW.md#hourly-render-batches).
A failed QC check also triggers a new take. `radio qc` checks cached clips
independently. With `--quarantine`, it removes failing mappings and their
source WAVs while keeping the Opus files and a log for inspection.

The renderer publishes the hashed Ogg before atomically updating each segment's
entry in `out/cache/index.json`. It also keeps the synthesized 24 kHz audio in
`out/cache/sources/<source_key>.wav`, so a change to the post-processing needs no
synthesis. To force a new take, remove that WAV and the segment's index entry.
Rerun the same command to resume. The legacy
import uses the exact reference WAV, segment ID and matching spoken script
before applying the same audio pipeline. Takes that require a newly inserted
pause are synthesized again. RTF is synthesis wall time divided by output
duration. Cached and imported takes have no new synthesis time.
[Cache format](../../docs/specs/storage.md#local-render-cache)

## Dead air

Post-processing runs on the whole assembled clip, before loudness
normalization. A 10 ms window is silent when its RMS is more than 40 dB below
the clip's speech level, which is the 95th percentile of the windows above
-60 dBFS. A burst under 30 ms with 150 ms of silence on both sides is a stray
click and counts as silence.

| Option | Default | Effect |
| --- | --- | --- |
| `--silence-db` | -40 | Threshold relative to the speech level. |
| `--silence-edge-ms` | 60 | Silence kept at the start and end (at most 80). |
| `--pause-limit-ms` | 600 | Internal silences longer than this are compressed. |
| `--pause-keep-ms` | 350 | Length of a compressed silence (at least 320). |

Cuts use a 10 ms crossfade and trimmed edges a 10 ms fade. The kept margins (60
ms at the edges, 175 ms on each side of a compressed pause) protect soft
consonants and breaths. The 300 ms `[pause]` and 320 ms turn gaps are under the
limit. When the takes around such a gap add enough silence to pass 600 ms, the
whole silence becomes 350 ms.

The pipeline version (`PIPELINE_VERSION`, now 3) is part of the engine ID and so
of the render key. Non-default settings are added to the engine ID. The render
report lists leading, trailing and longest internal silence before and after for
each clip it processes.

## Retouch cached clips

`radio retouch [--cache out/cache] [--json]` applies the post-processing to an
existing cache without the GPU. A clip with no source WAV is decoded, trimmed,
normalized and encoded again, which costs one lossy generation. A clip with
nothing to cut is only marked. Each index entry is updated atomically with the
new digest, size, duration and measurements, and carries `pipeline_version`, so a
second run skips it. Changed silence settings apply only to clips that have a
source WAV. The first run copies the index to `index.pre-retouch.json`; old clip
files stay in `clips/`. The report gives silence before and after for each clip,
measured on the decoded audio, and the totals.

The command locks the cache, so it cannot run on a cache that is being rendered.
It also refuses to start while a render holds the GPU lock, unless `--force` is
given. `radio render` retouches an old clip itself when it meets one.
