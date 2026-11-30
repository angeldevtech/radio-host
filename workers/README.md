# workers

Adapters for external TTS runtimes. The Qwen3-TTS worker is **not copied**
here. `radio_render` launches `..\voices\workers\qwen_tts\worker.py`
with the Alpha venv (`ALPHA_WORKSPACE`, default `..\alpha`).
Put only radio-specific glue here (for example a batch manifest writer), if
any is needed.

## Local voice preview

From the worktree, run:

```powershell
python workers/preview/run.py --out out/preview-v1
```

This uses the Voices Qwen worker runtime in Alpha's existing Qwen Python
environment on CUDA. It verifies Alpha's local model manifests before loading
each model. Set `ALPHA_WORKSPACE` or `VOICES_WORKSPACE` if those checkouts
are outside `..`. FFmpeg must be on PATH. The runner
holds the shared GPU lock described in [the workflow](../docs/WORKFLOW.md).

Open `index.html` in the output folder to play the 24 kHz mono WAVs offline.
The folder also contains the reference transcripts and `report.md` with
generation timings, real-time factors, peak GPU allocation, and loudness.
The samples are selected by segment ID in `preview/selection.json`.

The slower and sentence-paced takes use 1.7B Base by default. After listening,
rerun with `--prefer en_h3=0.6B-Base`, for example, to use another pipeline
for that host. Repeat the flag for multiple hosts. Each run replaces the
preview WAVs and reports at the given location.
