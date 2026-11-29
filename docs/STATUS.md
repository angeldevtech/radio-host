# Status

Last updated: 2026-11-29 (R1 implementation)

| Phase | State | Notes |
| --- | --- | --- |
| R0 scaffold | in review | Agent docs, plan, specs, routine prompts, folder skeleton. Research in `docs/research/`. No code yet. |
| R1 core + validate | in review | Rust workspace, v1 models and track keys, validation and coverage, catalog build and diff, read-only metadata scan, and CLI fixtures. |
| R2 voices + render | | |
| R3 generic pack | | |
| R4 trivia routine | | |
| R5 storage + sync | | |
| R6 studio | | |
| R7 news | | |
| R8 refresh + bridges | | |
| S1 Sentio integration | | lives in `sentio-native` |

## Open

- Owner: news interests, station and host names (`docs/PLAN.md` §9).
- Not measured yet: Qwen 0.6B Base clone quality vs ElevenLabs (ES/EN, blind A/B); quantized CPU RTF and RSS on the 2 vCPU Actions runner; real Opus sizes.
- Not verified: Claude Pro daily scheduled-run quota; unattended Codex cloud schedules on Plus.
