#!/usr/bin/env python3
"""Subset Inter, the text font, Phosphor, the icons, and the Noto fallback fonts.

Usage: subset_fonts.py <charset-corpus> <fonts-dir> <output-dir>

The charset corpus is the deterministic character set exported by
fluent-zero-build during the GUI crate's build (every character used across
all .ftl translations). Each expected source font in <fonts-dir> is subsetted
down to exactly those codepoints and written to <output-dir> under the same
name, keeping all OpenType layout features so complex-script shaping
(Devanagari/Bengali conjuncts) keeps working.

Inter draws file names too, so it keeps whole scripts instead of the corpus: see
subset_inter. Phosphor keeps the icons in ICONS, under the characters the app writes
them as.

Exit status is non-zero if any expected font is missing or fails to subset.
The GUI build relies on this: absent fonts are skipped gracefully by build.rs
before this script runs, but once fonts are present, a broken font or
toolchain must fail the build loudly.
"""

import os
import sys
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont, newTable
from fontTools.ttLib.tables._c_m_a_p import CmapSubtable

# Expected sources in <fonts-dir> (downloaded by scripts/fetch_fonts.sh).
# To cover another script, add the font here and to fetch_fonts.sh.
FONTS = [
    "NotoSansSC-Regular.otf",
    "NotoSansTC-Regular.otf",
    "NotoSansJP-Regular.otf",
    "NotoSansKR-Regular.otf",
    "NotoSansBengali-Regular.ttf",
    "NotoSansDevanagari-Regular.ttf",
    "NotoSansArabic-Regular.ttf",
    "NotoSansSymbols2-Regular.ttf",
]

INTER = "Inter-Variable.ttf"
# Latin (with Vietnamese), Greek and Cyrillic, punctuation, currencies, letterlike symbols,
# arrows and mathematical operators.
INTER_RANGES = [
    (0x0020, 0x007E),
    (0x00A0, 0x024F),
    (0x02B0, 0x03FF),
    (0x0400, 0x052F),
    (0x1E00, 0x1EFF),
    (0x2000, 0x209F),
    (0x20A0, 0x20BF),
    # Without ℹ, which is an icon
    (0x2100, 0x2138),
    (0x213A, 0x214F),
    # Without ↗, another icon
    (0x2190, 0x2196),
    (0x2198, 0x22FF),
]

ICON_FONT = "Phosphor-Regular.ttf"
# The icons' size next to that of the text around them.
ICON_SCALE = 1.18
# The characters the app and its translations write icons as, and the Phosphor icon drawn for
# each: its codepoint in the source font (its name is at https://phosphoricons.com).
ICONS = {
    "↗": 0xE5DE,  # arrow-square-out
    "⏏": 0xE532,  # arrows-in-line-vertical
    "⏱": 0xE492,  # timer
    "⏳": 0xE2B2,  # hourglass
    "⏴": 0xE138,  # caret-left
    "⏵": 0xE13A,  # caret-right
    "⏶": 0xE08E,  # arrow-up
    "⏷": 0xE136,  # caret-down
    "▶": 0xE13A,  # caret-right
    "◀": 0xE138,  # caret-left
    "☁": 0xE1AA,  # cloud
    "☑": 0xE186,  # check-square
    "♻": 0xE010,  # tray-arrow-down
    "⚙": 0xE270,  # gear
    "⚠": 0xE4E0,  # warning
    "⚡": 0xE2DE,  # lightning
    "✅": 0xE184,  # check-circle
    "✓": 0xE182,  # check
    "✔": 0xE182,  # check
    "✨": 0xE6A2,  # sparkle
    "❌": 0xE4F6,  # x
    "❎": 0xE4FA,  # x-square
    "➕": 0xE3D4,  # plus
    "⭐": 0xE46A,  # star
    "ℹ": 0xE2CE,  # info
    "\ue629": 0xE6F0,  # paint-brush
    "🅰": 0xE6EE,  # text-aa
    "🌌": 0xEAAC,  # chart-scatter
    "🍰": 0xE15A,  # chart-pie-slice
    "🎨": 0xE6C8,  # palette
    "🎯": 0xE47C,  # target
    "🏠": 0xE2C2,  # house
    "🏷": 0xE478,  # tag
    "👁": 0xE220,  # eye
    "👥": 0xE1CA,  # copy
    "💬": 0xE4A2,  # translate
    "💻": 0xEAE8,  # terminal-window
    "💽": 0xE29E,  # hard-drive
    "💾": 0xE248,  # floppy-disk
    "📁": 0xE24A,  # folder
    "📂": 0xE256,  # folder-open
    "📄": 0xE230,  # file
    "📈": 0xE154,  # chart-line
    "📊": 0xE150,  # chart-bar
    "📋": 0xE198,  # clipboard-text
    "📍": 0xE316,  # map-pin
    "📎": 0xE2E2,  # link
    "📖": 0xE256,  # folder-open
    "📜": 0xEB7A,  # scroll
    "📥": 0xE010,  # tray-arrow-down
    "📦": 0xE1DA,  # cube
    "🔁": 0xE094,  # arrows-clockwise
    "🔄": 0xE036,  # arrow-clockwise
    "🔌": 0xE946,  # plug
    "🔍": 0xE30C,  # magnifying-glass
    "🔒": 0xE2FA,  # lock
    "🔗": 0xE2E2,  # link
    "🔥": 0xE242,  # fire
    "🔲": 0xE6D6,  # layout
    "🔳": 0xEC8C,  # grid-nine
    # egui-table-kit's marks for a column sorted from its largest and from its smallest value
    "🔺": 0xE03E,  # arrow-down
    "🔻": 0xE08E,  # arrow-up
    "🕒": 0xE19A,  # clock
    "🖥": 0xE32E,  # monitor
    "🖼": 0xE2CA,  # image
    "🗁": 0xE24A,  # folder
    "🗄": 0xE29E,  # hard-drive
    "🗑": 0xE4A6,  # trash
    "🛠": 0xE5D4,  # wrench
    "🛡": 0xE40A,  # shield
    "🧹": 0xEC54,  # broom
}

KEYBOARD_SYMBOLS = "⌥⌫⏎⇧⌘⎋⬅⬆⮨☁🔒⛓⮡⚡🛠"
# What egui-table-kit's own translations (its column menus) need beyond the app's, which the
# corpus doesn't have. `TABLE_KIT_CHARS` in `gui/fonts.rs` checks them.
TABLE_KIT_CHARS = "\u09dc切冪剛增擱昇欄游滑若順須鼠순야텍"


def human_size(num_bytes: int) -> str:
    if num_bytes >= 1 << 20:
        return f"{num_bytes / (1 << 20):.2f} MiB"
    if num_bytes >= 1 << 10:
        return f"{num_bytes / (1 << 10):.1f} KiB"
    return f"{num_bytes} B"


def subset_font(corpus: Path, src: Path, dst: Path) -> tuple[int, int]:
    """Subset src onto the corpus codepoints; return (codepoints, glyphs) kept."""
    import tempfile

    corpus_text = corpus.read_text(encoding="utf-8") + KEYBOARD_SYMBOLS + TABLE_KIT_CHARS
    with tempfile.NamedTemporaryFile(mode="w", encoding="utf-8", delete=False) as tf:
        tf.write(corpus_text)
        temp_corpus = tf.name

    try:
        subset.main(
            [
                str(src),
                f"--text-file={temp_corpus}",
                f"--output-file={dst}",
                # Keep shaping tables for the retained glyphs (Indic conjuncts).
                "--layout-features=*",
            ]
        )
    finally:
        Path(temp_corpus).unlink(missing_ok=True)

    font = TTFont(dst)
    codepoints = len(font.getBestCmap())
    glyphs = font["maxp"].numGlyphs
    font.close()
    return codepoints, glyphs


def subset_inter(src: Path, dst: Path) -> tuple[int, int]:
    """Subset Inter; return (codepoints, glyphs) kept.

    Keeps the weights from 400 to 700, at the optical size for small text. Digits get their
    tabular glyphs, all of one width: egui has no way to ask for OpenType's `tnum`.
    """
    import io

    from fontTools.varLib import instancer

    font = TTFont(src, recalcTimestamp=False)
    gsub = font["GSUB"].table
    tabular = {}
    for record in gsub.FeatureList.FeatureRecord:
        if record.FeatureTag == "tnum":
            for index in record.Feature.LookupListIndex:
                for table in gsub.LookupList.Lookup[index].SubTable:
                    tabular.update(getattr(table, "ExtSubTable", table).mapping)
    for table in font["cmap"].tables:
        for digit in range(ord("0"), ord("9") + 1):
            # The tables share their mappings: one already changed has no further one.
            if digit in table.cmap:
                table.cmap[digit] = tabular.get(table.cmap[digit], table.cmap[digit])

    font = instancer.instantiateVariableFont(font, {"opsz": 14, "wght": (400, 400, 700)})
    buffer = io.BytesIO()
    font.save(buffer)
    buffer.seek(0)
    font = TTFont(buffer, recalcTimestamp=False)

    options = subset.Options()
    options.layout_features = ["ccmp", "kern", "locl", "mark", "mkmk"]
    options.hinting = False
    options.recalc_timestamp = False
    subsetter = subset.Subsetter(options)
    subsetter.populate(unicodes=[c for lo, hi in INTER_RANGES for c in range(lo, hi + 1)])
    subsetter.subset(font)
    font.save(dst)
    return len(font.getBestCmap()), font["maxp"].numGlyphs


def subset_icons(src: Path, dst: Path) -> tuple[int, int]:
    """Keep Phosphor's glyphs for ICONS, under their characters; return (codepoints, glyphs) kept."""
    font = TTFont(src, recalcTimestamp=False)
    cmap = font.getBestCmap()
    icons = {ord(char): cmap[codepoint] for char, codepoint in ICONS.items()}
    table = newTable("cmap")
    table.tableVersion = 0
    table.tables = []
    # A table for the first plane's characters and one for all: some readers want both
    for encoding, table_format in [(3, 4), (10, 12)]:
        subtable = CmapSubtable.newSubtable(table_format)
        subtable.platformID, subtable.platEncID, subtable.language = 3, encoding, 0
        subtable.cmap = {c: glyph for c, glyph in icons.items() if table_format == 12 or c <= 0xFFFF}
        table.tables.append(subtable)
    font["cmap"] = table
    # Larger next to the text; egui's own scaling of a font leaves gaps after its glyphs
    font["head"].unitsPerEm = round(font["head"].unitsPerEm / ICON_SCALE)

    options = subset.Options()
    options.layout_features = []  # Ligatures, from the icons' names
    options.hinting = False
    options.recalc_timestamp = False
    subsetter = subset.Subsetter(options)
    subsetter.populate(unicodes=icons)
    subsetter.subset(font)
    # The source says that every glyph starts at 0, which puts the icons too far to the left
    glyphs = font["glyf"]
    for glyph in icons.values():
        glyphs[glyph].recalcBounds(glyphs)
        advance, _ = font["hmtx"][glyph]
        font["hmtx"][glyph] = (advance, glyphs[glyph].xMin)
    font.save(dst)
    return len(font.getBestCmap()), font["maxp"].numGlyphs


def find_charset_corpus(repo_root: Path) -> Path | None:
    """Finds the most recently generated fluent_charset.txt in cargo's target directory."""
    target_dir = Path(os.environ.get("CARGO_TARGET_DIR") or repo_root / "target")
    candidates = []
    if target_dir.is_dir():
        for path in target_dir.glob("**/fluent_charset.txt"):
            if path.is_file() and path.stat().st_size > 0:
                candidates.append((path.stat().st_mtime, path))
    if candidates:
        candidates.sort(key=lambda x: x[0], reverse=True)
        return candidates[0][1]
    return None


def main(argv: list[str]) -> int:
    repo_root = Path(__file__).resolve().parent.parent

    if len(argv) == 4:
        corpus = Path(argv[1])
        fonts_dir = Path(argv[2])
        out_dir = Path(argv[3])
    elif len(argv) == 1:
        corpus_opt = find_charset_corpus(repo_root)
        if corpus_opt is None:
            print(
                "error: charset corpus not found in target/. Run `cargo check -p edirstat-gui` first or pass paths explicitly.",
                file=sys.stderr,
            )
            print(__doc__, file=sys.stderr)
            return 2
        corpus = corpus_opt
        fonts_dir = repo_root / "crates/edirstat-gui/assets/fonts/raw"
        out_dir = repo_root / "crates/edirstat-gui/assets/fonts"
    else:
        print(__doc__, file=sys.stderr)
        return 2

    if not corpus.is_file():
        print(f"error: charset corpus not found: {corpus}", file=sys.stderr)
        return 2
    if not fonts_dir.is_dir():
        print(f"error: fonts directory not found: {fonts_dir}", file=sys.stderr)
        return 2
    out_dir.mkdir(parents=True, exist_ok=True)

    failures = []
    for name in [INTER, ICON_FONT, *FONTS]:
        src = fonts_dir / name
        if not src.is_file():
            print(
                f"error: expected font missing: {src} (run scripts/fetch_fonts.sh)",
                file=sys.stderr,
            )
            failures.append(name)
            continue
        dst = out_dir / name
        try:
            if name == INTER:
                codepoints, glyphs = subset_inter(src, dst)
            elif name == ICON_FONT:
                codepoints, glyphs = subset_icons(src, dst)
            else:
                codepoints, glyphs = subset_font(corpus, src, dst)
        except Exception as e:  # noqa: BLE001 — report per font, then fail the run
            print(f"error: subsetting {name} failed: {e}", file=sys.stderr)
            failures.append(name)
            continue
        before = src.stat().st_size
        after = dst.stat().st_size
        print(
            f"{name}: {human_size(before)} -> {human_size(after)} "
            f"({after / before:.2%}), {codepoints} codepoints / {glyphs} glyphs"
        )

    if failures:
        print(
            f"error: {len(failures)}/{len(FONTS) + 2} fonts failed: {', '.join(failures)}",
            file=sys.stderr,
        )
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
