# workers

Adapters for external TTS runtimes. The Qwen3-TTS worker is **not copied**
here. `radio_render` launches `..\voices\workers\qwen_tts\worker.py`
with the Alpha venv (`ALPHA_WORKSPACE`, default `..\alpha`).
Put only radio-specific glue here (for example a batch manifest writer), if
any is needed.
