"""Build manuscript.pdf from ../manuscript.md (markdown-it, then headless Chromium).

Usage, from the repository root: python3 docs/preprint/zenodo/build_pdf.py
Needs the Python package markdown-it-py and a chromium binary on PATH.
"""
import pathlib, subprocess
from markdown_it import MarkdownIt

HERE = pathlib.Path(__file__).resolve().parent
SRC = HERE.parent / "manuscript.md"
HTML = HERE.parent / "manuscript.html"  # beside figures/ so image paths resolve
CSS = """
body { font-family: 'DejaVu Serif', Georgia, serif; font-size: 10.5pt; line-height: 1.4; max-width: 17cm; margin: auto; }
h1 { font-size: 16pt; } h2 { font-size: 13pt; margin-top: 1.4em; } h3 { font-size: 11pt; }
table { border-collapse: collapse; font-size: 8.5pt; margin: 0.6em 0; }
th, td { border: 1px solid #999; padding: 2px 4px; vertical-align: top; }
pre { font-size: 8.5pt; background: #f4f4f4; padding: 6px; white-space: pre-wrap; }
img { max-width: 100%; }
.hat { display: inline-block; line-height: 1; }  /* one box: a page break cannot split it */
.hat::before { content: "\\02C6"; display: block; height: 0.3em; line-height: 1.1; text-align: center; }
h2, h3 { break-after: avoid; }
tr, img { break-inside: avoid; } table { break-inside: avoid; }
"""

TITLE = SRC.read_text(encoding="utf-8").splitlines()[0].lstrip("# ")
html = MarkdownIt("commonmark").enable("table").render(SRC.read_text(encoding="utf-8"))
html = html.replace("β\u0302", '<span class="hat">β</span>')  # the fonts fuse a combining hat into β
HTML.write_text(f"<!doctype html><html><head><meta charset='utf-8'><title>{TITLE}</title><style>{CSS}</style></head><body>{html}</body></html>", encoding="utf-8")
try:
    subprocess.run(["chromium", "--headless", "--no-pdf-header-footer", f"--print-to-pdf={HERE / 'manuscript.pdf'}", HTML.as_uri()], check=True)
finally:
    HTML.unlink()
