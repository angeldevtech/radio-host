# radio_render

- `tts::qwen`: persistent subprocess client for `..\voices\workers\qwen_tts`
  (JSONL over stdin, PCM s16le 24 kHz over stdout after `_alpha_pcm_bytes`
  headers; reference: `voices/scripts/benchmark.py`). Keeps one model warm
  per batch and reuses the prepared reference. Splits text under 2048 bytes.
- `tts::qwen_cpu`: quantized Qwen3-TTS 0.6B Base CPU port (GGML/GGUF), for the Actions runner. Same voice reference as the GPU path.
- `tts::http`: optional paid TTS (ElevenLabs, Cartesia), API key only in Actions secrets.
- `dsp`: resample to 48 kHz (rubato), loudness (ebur128) to −16 LUFS / −1 dBTP, limiter.
- `encode`: Ogg Opus mono 32 kbps (opus + ogg, RFC 7845).
- Writes metrics per clip: RTF, LUFS, dBTP, bytes, duration.
