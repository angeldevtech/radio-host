# Status

Last updated: 2026-12-13 (public `radio-host` copy)

This public copy ships a 50-song sample library (`library/dev_windows_main.json`)
with its song segments, identities and tag corrections. History was rewritten
so that every commit holds only those 50 songs. Counts below that mention the
full library (871 or 926 tracks) describe the private run and are kept as a
record.

| Phase | State | Notes |
| --- | --- | --- |
| R0 scaffold | in review | Agent docs, plan, specs, routine prompts, folder skeleton. Research in `docs/research/`. No code yet. |
| R1 core + validate | in review | Rust workspace, v1 models and track keys, validation and coverage, catalog build and diff, read-only metadata scan, and CLI fixtures. |
| Library identity | in review | Multi-root scan, provisional keys, identity overrides, and a prioritized queue. A 50-song sample manifest and its coverage snapshot are checked in. |
| Station cast and song coverage | in review | Three hosts per station read news. Coverage now tracks intros, outros, release trivia, and distinct trivia. |
| R2 voices + render | in progress | Local Qwen voice preview runner compares VoiceDesign and both Base models for the six hosts. Voice cloning benchmark on the local GPU: VoxCPM2, Ming 0.5B, dots.tts SOAR, Fish Drama 3, MOSS-TTS 8B Q8 and LongCat 3.5B rendered the fixed set from the v1 references (`workers/bench/`). The blind listening page awaits owner scores. See the [local TTS shortlist and benchmark plan](research/sota-tts.md). |
| R3 generic pack | approved | 48 h baseline per station (1,710 `es`, 1,728 `en`), owner review 2026-12-06. |
| R4 trivia routine | in review | Tone-v2 approved in direction by the owner. All 50 demo tracks (Library/Playlist 001) have at least 4 segments per station (47 new tracks: 500 segments, 470 approved; 3 from the tone sample). Review sheets in `docs/review/`. |
| R5 storage + sync | | |
| R6 studio | | |
| R7 news | | |
| R8 refresh + bridges | | |
| S1 Sentio integration | v2 on sentio-native develop | Android radio plays Playlist 001 bundle (608 clips, `out/bundle-p001`, 25 MB) with 5 break styles; see `sentio-native/docs/plans/radio-automode.md`. Render: MOSS, 5 hosts on synthetic placeholder voices. |

## Open

- The Windows scan found 926 unique tracks in 1,100 files and merged 174
  duplicates. Of those tracks, 16 have complete tags and 910 await identity.
  There are 176 tracks with video IDs. The identity routine can work through
  the queue as the owner adds tags.
- Full private library (871 tracks): every song had approved segments on both
  stations. In this copy, all 50 sample songs meet the four-segment minimum on
  both stations (`radio ingest`, then `content/coverage.json`).
  The [hourly batch](WORKFLOW.md#hourly-render-batches) renders the generic
  baseline and Playlist 016 with MOSS, checks audio and publishes the
  partial bundle while the cache grows. Five hosts still use synthetic
  reference voices. The owner controls the hourly Task Scheduler task.
- Station names: Sobredosis FM (`es`), Overdrive FM (`en`).
- Measurements pending for Qwen 0.6B Base with original synthetic references vs ElevenLabs (ES/EN, blind A/B), quantized CPU RTF and RSS on the 2 vCPU Actions runner, and real Opus sizes.
- Not verified: Claude Pro daily scheduled-run quota; unattended Codex cloud schedules on Plus.
