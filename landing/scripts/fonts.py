"""Cuts the fonts of the site down to the characters that it uses: src/assets/fonts/.

usage: python3 scripts/fonts.py <SchibstedGrotesk[wght].ttf> <JetBrainsMono[wght].ttf>

Needs `pip install fonttools brotli`, and the two full fonts, from the addresses in
src/assets/fonts/OFL.txt. Inter and Fraunces come from the Mac app, whose windows the site draws.
"""
import io
import pathlib
import sys

from fontTools.subset import Options, Subsetter
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

SITE = pathlib.Path(__file__).resolve().parent.parent
APP = SITE.parent / "tofa-app/src-tauri/ui/assets/fonts"
ASCII = "".join(map(chr, range(0x20, 0x7F)))
TEXT = ASCII + "’‘“”…–—·→←↑↓×é©"
TERMINAL = TEXT + "⌘❯›█░─│┌┐└┘├┤┬┴┼•"


def cut(source, name, text, weight, features):
    """Keeps some characters, and one weight or a range of them. The other axes stay as they are drawn."""
    font = TTFont(source, recalcTimestamp=False)
    axes = {axis.axisTag: weight if axis.axisTag == "wght" else axis.defaultValue for axis in font["fvar"].axes}
    whole = io.BytesIO()
    instantiateVariableFont(font, axes).save(whole)
    font = TTFont(whole, recalcTimestamp=False)
    options = Options(layout_features=features, name_IDs=[0, 1, 2, 3, 4, 5, 6, 13, 14], notdef_outline=True)
    subsetter = Subsetter(options)
    subsetter.populate(text=text)
    subsetter.subset(font)
    if missing := [char for char in text if ord(char) not in font.getBestCmap()]:
        sys.exit(f"{source} does not have {''.join(missing)}")
    font.flavor = "woff2"
    font.save(SITE / "src/assets/fonts" / name)
    print("✓", name)


schibsted, jetbrains = sys.argv[1:]
cut(schibsted, "schibsted-grotesk.woff2", TEXT, (400, 900), ["kern", "liga", "ccmp", "tnum", "mark"])
cut(jetbrains, "jetbrains-mono.woff2", TERMINAL, (400, 700), ["kern", "ccmp"])
cut(APP / "Inter-latin.woff2", "inter-app.woff2", ASCII + "…", 600, ["kern"])
cut(APP / "Fraunces-latin.woff2", "fraunces-tofa.woff2", "TOFA", 700, ["kern"])
