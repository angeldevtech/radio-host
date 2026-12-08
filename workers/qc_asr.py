"""Transcribe cached Opus clips and score script word recall on CPU."""
import json
import re
import sys
import time
import unicodedata
from collections import Counter

from faster_whisper import WhisperModel
from num2words import num2words


def tokens(text, lang):
    def spell_number(match):
        return num2words(int(match[0]), lang=lang)

    separator = "." if lang == "es" else ","
    grouping = rf"\b[0-9]{{1,3}}(?:{re.escape(separator)}[0-9]{{3}})+\b"
    text = re.sub(grouping, lambda match: match[0].replace(separator, ""), text.casefold())
    text = re.sub(r"\b[0-9]{1,9}\b", spell_number, text)
    text = unicodedata.normalize("NFKD", text)
    text = "".join(char for char in text if not unicodedata.combining(char))
    text = text.replace("'", "").replace("\u2019", "")
    return re.findall(r"[^\W_]+", text)


def main():
    model_name, budget = sys.argv[1:]
    budget = int(budget)
    jobs = json.load(sys.stdin)
    started = time.monotonic()
    model = WhisperModel(model_name, device="cpu", compute_type="int8", cpu_threads=4)
    results = {}
    for job in jobs:
        if budget and time.monotonic() - started >= budget:
            break
        lang = {"es": "es", "en": "en"}.get(job["lang"])
        segments, _ = model.transcribe(
            job["path"], language=lang, beam_size=3, condition_on_previous_text=False
        )
        text = " ".join(segment.text.strip() for segment in segments)
        expected_words = tokens(job["text"], lang or "en")
        actual_words = tokens(text, lang or "en")
        expected, actual = Counter(expected_words), Counter(actual_words)
        results[job["id"]] = {
            "text": text,
            "recall": sum((expected & actual).values()) / max(1, sum(expected.values())),
        }
        if job.get("exact"):
            results[job["id"]]["exact"] = bool(expected_words) and expected_words == actual_words
    json.dump(results, sys.stdout, ensure_ascii=False)


if __name__ == "__main__":
    main()
