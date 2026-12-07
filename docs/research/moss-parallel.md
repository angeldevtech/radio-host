# MOSS-TTS server concurrency

Keep the renderer at one in-flight request. The pinned OpenMOSS v0.3.0
server for MOSS-TTS 8B v1.5 Q8_0 queues overlapping HTTP requests while
one request generates audio.

The installed executable's `--help` lists `--n-batch` (512 by default)
and `--n-ctx` (8192 by default, set to 2048 by Radio). The executable
rejected `-np`, `--parallel`, `-cb`, `--cont-batching` and `--ctx-size`
with exit code 2 before loading weights.

In the bench source at `bfb1f465e0a86fb5a52bbf93e67ceba4b7d0b4e1`,
`src/server/moss_tts_server.cpp` holds the same `gen_mu` across
`openmoss::generate()` for `/tts`, `/v1/audio/speech` and streaming.
`src/model.cpp` creates one libllama context. `src/pipeline.cpp` clears
its KV cache for every generation and assigns all prompt and decode
tokens to sequence 0. The batch setting chunks tokens within that
sequence. The context setting sizes the shared KV cache. The bench
README and `docs/STATUS.md` confirm that generation is serialized.

| In-flight requests | Run | Wall time | Audio s/wall s | Render RTF | Peak board VRAM |
| --- | --- | ---: | ---: | ---: | ---: |
| 1 | Historical render batch | 37.57 min | 0.970 | 0.788 | 15,325 MiB |
| 2 | Skipped after source review | — | — | — | — |
| 3 | Skipped after source review | — | — | — | — |

The historical row comes from the local `out/render-batches/ledger.jsonl`
entry at `2026-12-07T02:36:19.4989596+00:00` for Radio commit `725b9f8`.
It recorded 438 rendered clips, 2 render failures, 438 QC and ASR
checks, 14 QC flags, and 2,185.88 s of new bundled audio. Its RTF
includes retakes for successfully rendered clips. Peak system RAM
and per-request RTF were unavailable in the ledger.

Inspection met the stop condition before GPU testing. The fixed-set
baseline, concurrent renders, QC comparison and 20-minute batch were
skipped. The GPU lock and watchdog were unnecessary.
