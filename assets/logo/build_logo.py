"""Generates every cister-mcp logo variant from the geometry below.

Usage: build_logo.py <output dir>

Same seal, colours and letter grid as cister's own logo (cister/assets/logo/build_logo.py);
this copy only adds the letters '-', 'm' and 'p' and spells "cister-mcp".
"""
import sys
from pathlib import Path

OUT = Path(sys.argv[1])
RUBRIC, INK, PARCH = "#B7410E", "#1A1714", "#F4EFE6"
WORD = "cister-mcp"

TILE = "M56 0H200A56 56 0 0 1 256 56V200A56 56 0 0 1 200 256H56A56 56 0 0 1 0 200V56A56 56 0 0 1 56 0Z"
# 1098: stroke 24, counter 32, 4-unit grid
GLYPH = "M60 40H140V96H172V40H196V120H140V216H60V192H116V120H60ZM84 64H116V96H84Z"
# cut for sizes under 48 px: stroke 32, 16-unit grid
GLYPH_SMALL = "M48 48H144V112H176V48H208V144H144V208H48V176H112V144H48ZM80 80H112V112H80Z"

# letters: x-height 120, ascender 48, descender 48, stroke 24; origin at the top of the x-height
LETTERS = {
    "c": (96, "M0 0H96V24H24V96H96V120H0Z"),
    "i": (24, "M0 0H24V120H0ZM0 -48H24V-24H0Z"),
    "s": (96, "M0 0H96V24H24V48H96V120H0V96H72V72H0Z"),
    "t": (84, "M24 -48H48V0H84V24H48V96H84V120H24V24H0V0H24Z"),
    "e": (96, "M0 0H96V72H24V96H96V120H0ZM24 24H72V48H24Z"),
    "r": (72, "M0 0H72V24H24V120H0Z"),
    "-": (48, "M0 48H48V72H0Z"),
    "m": (168, "M0 0H168V120H144V24H96V120H72V24H24V120H0Z"),
    "p": (96, "M0 0H96V120H24V168H0ZM24 24H72V96H24Z"),
}
GAP = 24
ASC, DESC = 48, 48


def shift(d, dx, dy):
    """Shifts a path made only of absolute M/H/V/Z commands."""
    out, i, toks = [], 0, d.replace("M", " M ").replace("H", " H ").replace("V", " V ").replace("Z", " Z ").split()
    while i < len(toks):
        t = toks[i]
        if t == "M":
            out.append(f"M{int(toks[i+1]) + dx} {int(toks[i+2]) + dy}"); i += 3
        elif t == "H":
            out.append(f"H{int(toks[i+1]) + dx}"); i += 2
        elif t == "V":
            out.append(f"V{int(toks[i+1]) + dy}"); i += 2
        else:
            out.append("Z"); i += 1
    return "".join(out)


def wordmark(x0, ytop):
    """Single path for WORD; returns (d, width)."""
    x, parts = x0, []
    for ch in WORD:
        w, d = LETTERS[ch]
        parts.append(shift(d, x, ytop))
        x += w + GAP
    return "".join(parts), x - GAP - x0


WM_W = wordmark(0, 0)[1]
WM_H = ASC + 120 + DESC


def svg(w, h, title, body):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}" role="img" '
            f'aria-labelledby="title">\n  <title id="title">{title}</title>\n{body}</svg>\n')


def symbol(fill, glyph=GLYPH, dx=0, dy=0):
    t = f' transform="translate({dx} {dy})"' if dx or dy else ""
    return f'  <g id="symbol"{t}><path fill="{fill}" fill-rule="evenodd" d="{TILE}{glyph}"/></g>\n'


def word(fill, x0, ytop):
    return f'  <g id="wordmark"><path fill="{fill}" fill-rule="evenodd" d="{wordmark(x0, ytop)[0]}"/></g>\n'


H_W = 256 + 64 + WM_W               # horizontal: seal, 64 gap, wordmark (x-height centred on the seal)
S_W, S_H = WM_W, 256 + 48 + WM_H    # stacked
S_DX = (S_W - 256) // 2

files = {}
for name, tile, text in (("color", RUBRIC, INK), ("color-on-dark", RUBRIC, PARCH), ("black", "#000000", "#000000"),
                         ("white", "#FFFFFF", "#FFFFFF")):
    files[f"cister-mcp-horizontal-{name}.svg"] = svg(H_W, 256, WORD, symbol(tile) + word(text, 320, 68))
    files[f"cister-mcp-stacked-{name}.svg"] = svg(S_W, S_H, WORD, symbol(tile, dx=S_DX) + word(text, 0, 304 + ASC))
for name, text in (("black", "#000000"), ("white", "#FFFFFF")):
    files[f"cister-mcp-wordmark-{name}.svg"] = svg(WM_W, WM_H, WORD, word(text, 0, ASC))

OUT.mkdir(parents=True, exist_ok=True)
for name, text in files.items():
    (OUT / name).write_text(text, encoding="utf-8")

print(f"{len(files)} files; wordmark {WM_W}x{WM_H}; horizontal {H_W}x256; stacked {S_W}x{S_H}")
