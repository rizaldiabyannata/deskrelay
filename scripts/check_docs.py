"""Jalankan dengan Python 3 dari repo DeskRelay."""
from pathlib import Path
import re
import csv

root = Path(__file__).resolve().parents[1]
docs = root / "docs"
pages = [
    page for page in root.rglob("*.md")
    if not {".git", "target", "node_modules"}.intersection(page.relative_to(root).parts)
]
for page in pages:
    for link in re.findall(r'\]\(([^)]+)\)', page.read_text(encoding="utf8")):
        if "://" in link:
            continue
        path, _, anchor = link.partition("#")
        dest = page.parent / path if path else page
        assert dest.is_file(), (page, link)
        if anchor:
            assert f'id="{anchor}"' in dest.read_text(encoding="utf8"), link

with (docs / "backlog.csv").open(encoding="utf-8-sig", newline="") as stream:
    rows = list(csv.DictReader(stream))
board = (docs / "BACKLOG.md").read_text(encoding="utf8")
lines = [line for line in board.splitlines() if line.startswith("| <a id=")]
assert len(rows) == len(lines) and rows
seen = set()
for row, line in zip(rows, lines):
    key = row["ID"]
    assert key not in seen, key
    deps = set(row["Dependensi"].split()) - {"-"}
    assert deps <= seen, (key, deps - seen)
    seen.add(key)
    cols = [col.strip() for col in line.strip("|").split("|")]
    assert cols[0].endswith(">"+key) and cols[1:3] == [row["Prioritas"], row["Judul"]], key
    assert cols[4:] == [row["Dependensi"], row["Status"]], key
    assert row["Fitur"] in cols[3] and row["PRD"].endswith(row["Fitur"]+".md"), key
    prd = (root / row["PRD"]).read_text(encoding="utf8")
    for field in ("ID", "Judul", "Kriteria", "Bukti"):
        assert row[field] in prd, (key, field)
print(f"OK · {len(pages)} Markdown · {len(seen)} tiket · tautan dan dependensi valid")
