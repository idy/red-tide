from pathlib import Path
import sys

from fontTools import subset

root = Path(__file__).resolve().parents[1]
options = subset.Options()
font = subset.load_font(sys.argv[1], options)
sources = [root / "src/ui.rs", *sorted((root / "src/game").glob("*.rs"))]
glyphs = sorted({char for source in sources for char in source.read_text(encoding="utf-8") if not char.isascii()})
codes = set(range(32, 127)) | set(map(ord, glyphs))
missing = codes - font.getBestCmap().keys()
if missing:
    raise SystemExit(f"Missing characters: {sorted(missing)}")
subsetter = subset.Subsetter(options)
subsetter.populate(unicodes=codes)
subsetter.subset(font)
subset.save_font(font, root / "assets/fonts/Tide.ttf", options)
(root / "assets/fonts/glyphs.txt").write_text("".join(glyphs), encoding="utf-8")
