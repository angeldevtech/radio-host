"""Build a blind listening page for the TTS benchmark.

Reads every out/tts-bench/<engine>/metrics.json plus the Qwen v1 baseline in
out/preview-v1 and writes out/tts-bench/listen.html. Engines are shuffled and
labelled A, B, C... per row; scores and notes stay in the browser and can be
exported as JSON.

    python workers/bench/listen.py [--out out]
"""

import argparse
import html
import json
import os
import random
from pathlib import Path

TAKE_ALIASES = {"expression-directed": "directed", "expression-neutral": "neutral"}
TAKE_ORDER = ["station-id", "song", "bit", "neutral", "directed", "dialogue"]
# Folders whose takes replace the same (host, take) in another engine folder.
OVERRIDES = {"drama3-q4k-q8-retry": "drama3-q4k-q8"}


def load_engines(bench: Path) -> dict:
    """Return {engine: {(host, take): take_dict}}."""
    engines: dict = {}
    for metrics in sorted(bench.glob("*/metrics.json")):
        folder = metrics.parent.name
        data = json.loads(metrics.read_text(encoding="utf-8"))
        for t in data.get("takes", []):
            take = TAKE_ALIASES.get(t["take"], t["take"])
            engine = OVERRIDES.get(folder, folder)
            if take == "dialogue-native":
                engine, take = f"{engine}-native", "dialogue"
            listen = t.get("listen_wav") or t.get("wav")
            if not listen or not Path(listen).exists():
                continue
            entry = dict(t, take=take, listen_wav=listen, source=folder)
            key = (t["host"], take)
            slot = engines.setdefault(engine, {})
            # Retry folders win over the original take.
            if key not in slot or folder in OVERRIDES:
                slot[key] = entry
    return engines


def load_qwen(preview: Path) -> dict:
    out = {}
    for host_dir in preview.iterdir():
        if not host_dir.is_dir():
            continue
        host = host_dir.name
        if host.endswith("-dialogue"):
            lang = host.split("-")[0]
            wav = host_dir / f"Dialogue-{lang}.wav"
            if wav.exists():
                out[(host, "dialogue")] = {"listen_wav": str(wav), "text": "", "rtf": None}
            continue
        for take in ("station-id", "song", "bit"):
            wav = host_dir / f"1.7B-Base-{take}.wav"
            if wav.exists():
                out[(host, take)] = {"listen_wav": str(wav), "text": "", "rtf": None}
    return out


def rel(path: str, base: Path) -> str:
    return Path(os.path.relpath(Path(path), base)).as_posix()


def build(out_root: Path, seed: int) -> Path:
    bench = out_root / "tts-bench"
    engines = load_engines(bench)
    engines["qwen3-v1-1.7B-base"] = load_qwen(out_root / "preview-v1")
    rows = sorted(
        {k for e in engines.values() for k in e},
        key=lambda k: (k[0].startswith("es"), k[1] == "dialogue", k[0], TAKE_ORDER.index(k[1]) if k[1] in TAKE_ORDER else 99),
    )
    rng = random.Random(seed)
    refs = {}
    for host in {h for h, _ in rows}:
        ref = out_root / "preview-v1" / host / "ref.wav"
        if ref.exists():
            refs[host] = rel(str(ref), bench)

    parts = []
    for host, take in rows:
        cells = [(name, e[(host, take)]) for name, e in engines.items() if (host, take) in e]
        rng.shuffle(cells)
        text = next((c[1].get("text") for c in cells if c[1].get("text")), "")
        row_id = f"{host}/{take}"
        ref_html = (
            f'<div class="ref">Referencia: <audio controls preload="none" src="{html.escape(refs[host])}"></audio></div>'
            if host in refs else ""
        )
        items = []
        for i, (name, t) in enumerate(cells):
            label = chr(ord("A") + i)
            rtf = t.get("rtf")
            meta = f"{name}" + (f" · RTF {rtf:.2f}" if isinstance(rtf, (int, float)) else "")
            items.append(
                f'<div class="cell" data-row="{html.escape(row_id)}" data-label="{label}" data-engine="{html.escape(name)}">'
                f'<b>{label}</b> <audio controls preload="none" src="{html.escape(rel(t["listen_wav"], bench))}"></audio>'
                f'<select class="score"><option value="">–</option>'
                + "".join(f"<option>{n}</option>" for n in range(1, 6))
                + f'</select><span class="engine">{html.escape(meta)}</span></div>'
            )
        parts.append(
            f'<section><h2>{html.escape(host)} · {html.escape(take)}</h2>'
            f'<p class="text">{html.escape(text)}</p>{ref_html}{"".join(items)}'
            f'<input class="note" data-row="{html.escape(row_id)}" placeholder="Notas"></section>'
        )

    page = TEMPLATE.replace("{{ROWS}}", "\n".join(parts)).replace("{{COUNT}}", str(len(engines)))
    target = bench / "listen.html"
    target.write_text(page, encoding="utf-8")
    return target


TEMPLATE = """<!doctype html>
<html lang="es"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Escucha a ciegas TTS</title>
<style>
:root{--bg:#fff;--fg:#1b1b1b;--muted:#666;--line:#ddd;--accent:#0a6}
@media (prefers-color-scheme:dark){:root{--bg:#141414;--fg:#eee;--muted:#999;--line:#333;--accent:#3c9}}
body{background:var(--bg);color:var(--fg);font:15px/1.45 system-ui,sans-serif;margin:0 auto;max-width:960px;padding:16px}
section{border-top:1px solid var(--line);padding:12px 0}
h2{font-size:16px;margin:0 0 4px}.text,.ref{color:var(--muted);margin:4px 0}
.cell{display:flex;flex-wrap:wrap;align-items:center;gap:8px;margin:6px 0}
audio{height:32px;max-width:100%}.engine{display:none;color:var(--accent);font-size:13px}
body.reveal .engine{display:inline}.note{width:100%;box-sizing:border-box;margin-top:6px;padding:4px;background:var(--bg);color:var(--fg);border:1px solid var(--line)}
header{display:flex;flex-wrap:wrap;gap:8px;align-items:center}button{padding:6px 10px}
</style></head><body>
<header><h1 style="font-size:20px;margin:0 8px 0 0">Escucha a ciegas · {{COUNT}} motores</h1>
<button id="reveal">Revelar motores</button><button id="export">Exportar puntajes</button></header>
<p class="text">Las letras se barajan en cada fila. Puntúa de 1 (malo) a 5 (nivel ElevenLabs) en naturalidad, personaje y acento. Revela los motores solo al final. Copias de escucha normalizadas a −16 LUFS.</p>
{{ROWS}}
<script>
const KEY="tts-bench-scores";let s={};try{s=JSON.parse(localStorage.getItem(KEY)||"{}")}catch(e){}
const save=()=>{try{localStorage.setItem(KEY,JSON.stringify(s))}catch(e){}};
document.querySelectorAll(".cell").forEach(c=>{const k=c.dataset.row+"|"+c.dataset.engine,sel=c.querySelector("select");
 if(s[k])sel.value=s[k];sel.onchange=()=>{s[k]=sel.value;save()}});
document.querySelectorAll(".note").forEach(n=>{const k="note|"+n.dataset.row;n.value=s[k]||"";n.oninput=()=>{s[k]=n.value;save()}});
document.querySelectorAll("audio").forEach(a=>a.addEventListener("play",()=>document.querySelectorAll("audio").forEach(b=>{if(b!==a)b.pause()})));
document.getElementById("reveal").onclick=()=>document.body.classList.toggle("reveal");
document.getElementById("export").onclick=()=>{const b=new Blob([JSON.stringify(s,null,2)],{type:"application/json"});
 const a=document.createElement("a");a.href=URL.createObjectURL(b);a.download="tts-bench-scores.json";a.click()};
</script></body></html>
"""


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--out", default="out", type=Path)
    ap.add_argument("--seed", default=20261130, type=int)
    args = ap.parse_args()
    print(build(args.out, args.seed))


if __name__ == "__main__":
    main()
