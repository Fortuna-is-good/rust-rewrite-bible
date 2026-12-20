#!/usr/bin/env python3
"""Validate downloaded eBible VPL archives and print a concise report."""

from __future__ import annotations

import html
import re
import sys
import zipfile
from collections import Counter, defaultdict
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent
ZIPS = ROOT / "source-data" / "ebible_zips"

LINE_RE = re.compile(r"^(\S+)\s+(\d+):(\d+)([A-Za-z]?)\s+(.*)$")
TAG_RE = re.compile(r"<[^>]+>")

STANDARD_BOOKS = [
    "GEN", "EXO", "LEV", "NUM", "DEU", "JOS", "JDG", "RUT", "1SA", "2SA",
    "1KI", "2KI", "1CH", "2CH", "EZR", "NEH", "EST", "JOB", "PSA", "PRO",
    "ECC", "SNG", "ISA", "JER", "LAM", "EZK", "DAN", "HOS", "JOL", "AMO",
    "OBA", "JON", "MIC", "NAM", "HAB", "ZEP", "HAG", "ZEC", "MAL", "MAT",
    "MRK", "LUK", "JHN", "ACT", "ROM", "1CO", "2CO", "GAL", "EPH", "PHP",
    "COL", "1TH", "2TH", "1TI", "2TI", "TIT", "PHM", "HEB", "JAS", "1PE",
    "2PE", "1JN", "2JN", "3JN", "JUD", "REV",
]
BOOK_ALIASES = {
    "MAR": "MRK",
    "JOE": "JOL",
    "EZE": "EZK",
    "NAH": "NAM",
    "SOL": "SNG",
    "JOH": "JHN",
    "PHI": "PHP",
    "JAM": "JAS",
    "1JO": "1JN",
    "2JO": "2JN",
    "3JO": "3JN",
}


def strip_html(value: str) -> str:
    return re.sub(r"\s+", " ", html.unescape(TAG_RE.sub(" ", value))).strip()


def parse_about(raw: str) -> dict[str, str]:
    h1 = re.search(r"<h1[^>]*>(.*?)</h1>", raw, re.DOTALL | re.IGNORECASE)
    h2 = re.search(r"<h2[^>]*>(.*?)</h2>", raw, re.DOTALL | re.IGNORECASE)
    license_match = re.search(
        r"<p>\s*<a[^>]*>(.*?)</a>(.*?)</p>", raw, re.DOTALL | re.IGNORECASE
    )
    license_text = strip_html(license_match.group(0)) if license_match else ""
    if not license_text:
        for candidate in ("Public Domain", "Creative Commons", "CC BY"):
            if candidate.lower() in raw.lower():
                index = raw.lower().index(candidate.lower())
                license_text = strip_html(raw[max(0, index - 100):index + 250])
                break
    return {
        "title": strip_html(h1.group(1)) if h1 else "",
        "title_en": strip_html(h2.group(1)) if h2 else "",
        "license": license_text,
    }


def inspect_zip(path: Path) -> None:
    with zipfile.ZipFile(path) as archive:
        names = archive.namelist()
        txt_names = [name for name in names if name.endswith("_vpl.txt")]
        about_names = [name for name in names if name.endswith("_about.htm")]
        if len(txt_names) != 1:
            print(f"!! {path.name}: txt files = {txt_names}")
            return
        raw_text = archive.read(txt_names[0]).decode("utf-8-sig")
        about = archive.read(about_names[0]).decode("utf-8", errors="replace") if about_names else ""
        meta = parse_about(about)

    lines = raw_text.splitlines()
    book_order: list[str] = []
    seen_books: set[str] = set()
    chapters: dict[str, dict[int, dict[int, str]]] = defaultdict(lambda: defaultdict(dict))
    bad_lines: list[str] = []
    suffix_refs: list[str] = []
    duplicate_refs: list[str] = []
    raw_codes: Counter[str] = Counter()
    for line in lines:
        if not line.strip():
            continue
        match = LINE_RE.match(line)
        if not match:
            bad_lines.append(line[:120])
            continue
        raw_code, chapter_s, verse_s, suffix, text = match.groups()
        raw_codes[raw_code] += 1
        code = BOOK_ALIASES.get(raw_code, raw_code)
        if code not in seen_books:
            seen_books.add(code)
            book_order.append(code)
        chapter = int(chapter_s)
        verse = int(verse_s)
        if suffix:
            suffix_refs.append(f"{code} {chapter}:{verse}{suffix}")
        if verse in chapters[code][chapter]:
            duplicate_refs.append(f"{code} {chapter}:{verse}")
            continue
        chapters[code][chapter][verse] = text.strip()

    total_chapters = sum(len(value) for value in chapters.values())
    total_verses = sum(
        len(verses) for book in chapters.values() for verses in book.values()
    )
    standard_present = [book for book in STANDARD_BOOKS if book in chapters]
    extra_books = [book for book in book_order if book not in STANDARD_BOOKS]
    missing_books = [book for book in STANDARD_BOOKS if book not in chapters]

    gaps: list[str] = []
    for code in standard_present:
        for chapter, verses in sorted(chapters[code].items()):
            if not verses:
                continue
            high = max(verses)
            missing = [number for number in range(1, high + 1) if number not in verses]
            if missing:
                gaps.append(f"{code} {chapter}:{missing}")

    nonstandard_chapter_order: list[str] = []
    for code in standard_present:
        chapter_numbers = sorted(chapters[code])
        if chapter_numbers != list(range(1, len(chapter_numbers) + 1)):
            nonstandard_chapter_order.append(f"{code}:{chapter_numbers}")

    brackets = sum(line.count("[") + line.count("]") for line in lines)
    braces = sum(line.count("{") + line.count("}") for line in lines)
    entities = sum(line.count("&") for line in lines)
    angle_tags = sum(1 for line in lines if re.search(r"<[^>]+>", line))

    print("=" * 100)
    print(f"{path.name}: {meta['title']} / {meta['title_en']}")
    print(f"  license: {meta['license'][:180]}")
    print(
        f"  books={len(book_order)} standard={len(standard_present)} extra={extra_books} "
        f"missing={missing_books}"
    )
    print(
        f"  chapters={total_chapters} verses={total_verses} raw_lines={len(lines)} "
        f"bad={len(bad_lines)} suffix={len(suffix_refs)} dup={len(duplicate_refs)}"
    )
    print(
        f"  gaps={len(gaps)} chapter_order_issues={len(nonstandard_chapter_order)} "
        f"brackets={brackets} braces={braces} entities={entities} angle_tags={angle_tags}"
    )
    if book_order != [book for book in STANDARD_BOOKS if book in seen_books] + extra_books:
        print(f"  order: {book_order}")
    if raw_codes.keys() - set(STANDARD_BOOKS) - set(BOOK_ALIASES):
        print(f"  raw extra codes: {sorted(raw_codes.keys() - set(STANDARD_BOOKS) - set(BOOK_ALIASES))}")
    if bad_lines:
        print(f"  bad sample: {bad_lines[:3]}")
    if suffix_refs:
        print(f"  suffix sample: {suffix_refs[:8]}")
    if duplicate_refs:
        print(f"  duplicate sample: {duplicate_refs[:8]}")
    if gaps:
        print(f"  gaps sample: {gaps[:10]}")
    if nonstandard_chapter_order:
        print(f"  chapter order sample: {nonstandard_chapter_order[:8]}")
    if lines:
        print(f"  first: {lines[0][:140]}")
        print(f"  last:  {lines[-1][:140]}")


def main() -> int:
    paths = sorted(ZIPS.glob("*_vpl.zip"))
    if len(sys.argv) > 1:
        wanted = set(sys.argv[1:])
        paths = [path for path in paths if path.name.removesuffix("_vpl.zip") in wanted]
    for path in paths:
        try:
            inspect_zip(path)
        except Exception as error:
            print(f"!! {path.name}: {type(error).__name__}: {error}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
