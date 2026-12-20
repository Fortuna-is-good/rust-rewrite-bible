#!/usr/bin/env python3
"""Generate dependency-free Rust source modules from eBible VPL archives."""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import sys
import zipfile
from collections import defaultdict
from pathlib import Path

from translation_specs import LICENSE_NOTES, TRANSLATIONS, TranslationSpec


ROOT = Path(__file__).resolve().parent.parent
ZIPS = ROOT / "source-data" / "ebible_zips"
BOOK_NAMES_JSON = ROOT / "source-data" / "book_names_extracted.json"
DATA_DIR = ROOT / "src" / "data"
MANIFEST_JSON = ROOT / "tools" / "generated_manifest.json"

STANDARD_BOOKS = [
    "GEN", "EXO", "LEV", "NUM", "DEU", "JOS", "JDG", "RUT", "1SA", "2SA",
    "1KI", "2KI", "1CH", "2CH", "EZR", "NEH", "EST", "JOB", "PSA", "PRO",
    "ECC", "SNG", "ISA", "JER", "LAM", "EZK", "DAN", "HOS", "JOL", "AMO",
    "OBA", "JON", "MIC", "NAM", "HAB", "ZEP", "HAG", "ZEC", "MAL", "MAT",
    "MRK", "LUK", "JHN", "ACT", "ROM", "1CO", "2CO", "GAL", "EPH", "PHP",
    "COL", "1TH", "2TH", "1TI", "2TI", "TIT", "PHM", "HEB", "JAS", "1PE",
    "2PE", "1JN", "2JN", "3JN", "JUD", "REV",
]
BOOK_ORDER = {book: index + 1 for index, book in enumerate(STANDARD_BOOKS)}

ENGLISH_BOOK_NAMES = [
    "Genesis", "Exodus", "Leviticus", "Numbers", "Deuteronomy", "Joshua",
    "Judges", "Ruth", "1 Samuel", "2 Samuel", "1 Kings", "2 Kings",
    "1 Chronicles", "2 Chronicles", "Ezra", "Nehemiah", "Esther", "Job",
    "Psalms", "Proverbs", "Ecclesiastes", "Song of Solomon", "Isaiah",
    "Jeremiah", "Lamentations", "Ezekiel", "Daniel", "Hosea", "Joel", "Amos",
    "Obadiah", "Jonah", "Micah", "Nahum", "Habakkuk", "Zephaniah", "Haggai",
    "Zechariah", "Malachi", "Matthew", "Mark", "Luke", "John", "Acts",
    "Romans", "1 Corinthians", "2 Corinthians", "Galatians", "Ephesians",
    "Philippians", "Colossians", "1 Thessalonians", "2 Thessalonians",
    "1 Timothy", "2 Timothy", "Titus", "Philemon", "Hebrews", "James",
    "1 Peter", "2 Peter", "1 John", "2 John", "3 John", "Jude", "Revelation",
]
assert len(ENGLISH_BOOK_NAMES) == 66
ENGLISH_BOOK_BY_ID = dict(zip(STANDARD_BOOKS, ENGLISH_BOOK_NAMES))

BOOK_ALIASES = {
    "MAR": "MRK", "JOE": "JOL", "EZE": "EZK", "NAH": "NAM",
    "SOL": "SNG", "JOH": "JHN", "PHI": "PHP", "JAM": "JAS",
    "1JO": "1JN", "2JO": "2JN", "3JO": "3JN",
}

BIDI = "\u200e\u200f\u202a-\u202e\u2066-\u2069"
LINE_RE = re.compile(
    rf"^(\S+)\s+(\d+):(\d+)([A-Za-z]?)[{BIDI}]*[ \t]+(.*)$"
)
PLAIN_RE = re.compile(r"^(\S+)\s+(\d+):(\d+)([A-Za-z]?)[ \t]+(.*)$")


def coverage_books(coverage: str) -> list[str]:
    if coverage == "FullBible":
        return STANDARD_BOOKS
    if coverage == "OldTestament":
        return STANDARD_BOOKS[:39]
    if coverage == "NewTestament":
        return STANDARD_BOOKS[39:]
    raise ValueError(f"unknown coverage: {coverage}")


def load_vpl(spec: TranslationSpec) -> dict[str, dict[int, dict[int, str]]]:
    path = ZIPS / f"{spec.ebible_id}_vpl.zip"
    if not path.exists():
        raise FileNotFoundError(f"missing VPL archive for {spec.id}: {path}")
    with zipfile.ZipFile(path) as archive:
        names = [name for name in archive.namelist() if name.endswith("_vpl.txt")]
        if len(names) != 1:
            raise ValueError(f"{spec.id}: expected one *_vpl.txt, found {names}")
        raw = archive.read(names[0]).decode("utf-8-sig")

    expected = set(coverage_books(spec.coverage))
    chapters: dict[str, dict[int, dict[int, str]]] = defaultdict(
        lambda: defaultdict(dict)
    )
    unparsed: list[str] = []
    duplicate: list[str] = []
    unknown_codes: set[str] = set()
    ignored_extra: set[str] = set()

    for line_number, line in enumerate(raw.splitlines(), start=1):
        if not line.strip():
            continue
        match = LINE_RE.match(line) or PLAIN_RE.match(line)
        if not match:
            unparsed.append(f"{line_number}: {line[:120]!r}")
            continue
        raw_code, chapter_s, verse_s, _suffix, text = match.groups()
        code = BOOK_ALIASES.get(raw_code, raw_code)
        if code not in BOOK_ORDER:
            if code in expected:
                unknown_codes.add(code)
            else:
                ignored_extra.add(code)
            continue
        if code not in expected:
            ignored_extra.add(code)
            continue
        chapter = int(chapter_s)
        verse = int(verse_s)
        if chapter < 1 or verse < 1 or chapter > 65535 or verse > 65535:
            raise ValueError(
                f"{spec.id}: verse number out of u16 range at line {line_number}"
            )
        if verse in chapters[code][chapter]:
            duplicate.append(f"{code} {chapter}:{verse}")
            continue
        if "\x00" in text or "\r" in text or "\n" in text:
            raise ValueError(
                f"{spec.id}: unsupported control character at line {line_number}"
            )
        chapters[code][chapter][verse] = text

    if unparsed:
        raise ValueError(f"{spec.id}: unparsed VPL lines: {unparsed[:5]}")
    if duplicate:
        raise ValueError(f"{spec.id}: duplicate verses: {duplicate[:5]}")
    if unknown_codes:
        raise ValueError(f"{spec.id}: unknown expected book codes: {unknown_codes}")

    missing = [book for book in coverage_books(spec.coverage) if book not in chapters]
    if missing:
        raise ValueError(f"{spec.id}: missing books: {missing}")

    result: dict[str, dict[int, dict[int, str]]] = {}
    for book in coverage_books(spec.coverage):
        result[book] = {
            chapter: dict(sorted(verses.items()))
            for chapter, verses in sorted(chapters[book].items())
        }
        for chapter, verses in result[book].items():
            if not verses:
                raise ValueError(f"{spec.id}: empty chapter {book} {chapter}")
            # VPL intentionally contains empty verse-number slots for verses
            # omitted by the source text (for example Luke 17:36 in WEB).
            # We preserve those explicit numbers rather than inventing text.
    return result


def raw_string(text: str) -> str:
    if "\r" in text:
        raise ValueError("carriage return is not allowed in Rust raw strings")
    hashes = 4
    while f'"{"#" * hashes}' in text:
        hashes += 1
        if hashes > 16:
            raise ValueError("could not choose a safe raw-string delimiter")
    marker = "#" * hashes
    return f'r{marker}"{text}"{marker}'


def rust_string(text: str) -> str:
    escaped = (
        text.replace("\\", "\\\\")
        .replace('"', '\\"')
        .replace("\n", "\\n")
        .replace("\r", "\\r")
        .replace("\t", "\\t")
    )
    return f'"{escaped}"'


def generate_module(
    spec: TranslationSpec,
    chapters: dict[str, dict[int, dict[int, str]]],
    names: dict[str, str],
) -> tuple[str, dict[str, object]]:
    lines: list[str] = [
        "// @generated by tools/generate_rust.py; do not edit manually.",
        "#![allow(clippy::all)]",
        "",
        "use crate::model::{Book, Chapter, Coverage, LicenseKind, Testament, Verse};",
        "",
        "pub static BOOKS: &[Book] = &[",
    ]

    book_count = 0
    chapter_count = 0
    verse_count = 0
    text_chars = 0
    text_bytes = 0
    digest = hashlib.sha256()
    first_reference = ""
    first_text = ""
    last_reference = ""
    last_text = ""

    for book in coverage_books(spec.coverage):
        order = BOOK_ORDER[book]
        testament = "Testament::Old" if order <= 39 else "Testament::New"
        book_name = names[book]
        lines.extend(
            [
                "    Book {",
                f"        id: {rust_string(book)},",
                f"        order: {order},",
                f"        name: {raw_string(book_name)},",
                f"        english_name: {rust_string(ENGLISH_BOOK_BY_ID[book])},",
                f"        testament: {testament},",
                "        chapters: &[",
            ]
        )
        book_count += 1
        for chapter_number, verses in chapters[book].items():
            chapter_count += 1
            lines.extend(
                [
                    "            Chapter {",
                    f"                number: {chapter_number},",
                    "                verses: &[",
                ]
            )
            for verse_number, text in verses.items():
                verse_count += 1
                text_chars += len(text)
                text_bytes += len(text.encode("utf-8"))
                reference = f"{book} {chapter_number}:{verse_number}"
                if not first_reference:
                    first_reference = reference
                    first_text = text
                last_reference = reference
                last_text = text
                digest.update(
                    f"{book}\t{chapter_number}\t{verse_number}\t{text}\n".encode(
                        "utf-8"
                    )
                )
                lines.append(
                    f"                    Verse {{ number: {verse_number}, "
                    f"text: {raw_string(text)} }},"
                )
            lines.extend(["                ],", "            },"])
        lines.extend(["        ],", "    },"])

    lines.extend(
        [
            "];",
            "",
            "pub static TRANSLATION: crate::model::Translation = crate::model::Translation {",
            f"    id: {rust_string(spec.id)},",
            f"    language_code: {rust_string(spec.language_code)},",
            f"    language_name: {raw_string(spec.language_name)},",
            f"    language_name_en: {rust_string(spec.language_name_en)},",
            f"    title: {raw_string(spec.title)},",
            f"    title_en: {rust_string(spec.title_en)},",
            f"    abbreviation: {rust_string(spec.abbreviation)},",
            f"    year: {rust_string(spec.year)},",
            f"    source_id: {rust_string(spec.ebible_id)},",
            f"    source_url: {rust_string(f'https://ebible.org/Scriptures/{spec.ebible_id}_vpl.zip')},",
            f"    license: LicenseKind::{spec.license},",
            f"    license_note: {rust_string(LICENSE_NOTES[spec.license])},",
            f"    copyright: {raw_string(spec.copyright)},",
            f"    coverage: Coverage::{spec.coverage},",
            "    books: BOOKS,",
            "};",
            "",
        ]
    )

    summary = {
        "id": spec.id,
        "ebible_id": spec.ebible_id,
        "language_code": spec.language_code,
        "language": spec.language_name_en,
        "coverage": spec.coverage,
        "license": spec.license,
        "books": book_count,
        "chapters": chapter_count,
        "verses": verse_count,
        "text_chars": text_chars,
        "text_bytes": text_bytes,
        "sha256": digest.hexdigest(),
        "first_reference": first_reference,
        "first_text": first_text,
        "last_reference": last_reference,
        "last_text": last_text,
    }
    return "\n".join(lines), summary


def generate_mod_rs(specs: list[TranslationSpec]) -> str:
    lines = [
        "// @generated by tools/generate_rust.py; do not edit manually.",
        "",
    ]
    for spec in specs:
        lines.append(f"pub mod {spec.module};")
    lines.extend(
        [
            "",
            "use crate::model::Translation;",
            "",
            "pub static TRANSLATIONS: &[Translation] = &[",
        ]
    )
    for spec in specs:
        lines.append(f"    {spec.module}::TRANSLATION,")
    lines.extend(["];", ""])
    return "\n".join(lines)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--translations",
        help="comma-separated stable IDs to generate (default: all)",
    )
    parser.add_argument(
        "--no-mod",
        action="store_true",
        help="do not rewrite src/data/mod.rs or the manifest",
    )
    args = parser.parse_args()

    selected_ids = (
        {item.strip() for item in args.translations.split(",") if item.strip()}
        if args.translations
        else None
    )
    specs = [
        spec for spec in TRANSLATIONS if selected_ids is None or spec.id in selected_ids
    ]
    if selected_ids is not None:
        unknown = selected_ids - {spec.id for spec in specs}
        if unknown:
            raise SystemExit(f"unknown translation IDs: {sorted(unknown)}")

    if not BOOK_NAMES_JSON.exists():
        raise SystemExit(
            f"missing {BOOK_NAMES_JSON}; run tools/extract_book_names.py first"
        )
    book_names = json.loads(BOOK_NAMES_JSON.read_text(encoding="utf-8"))

    DATA_DIR.mkdir(parents=True, exist_ok=True)
    summaries: list[dict[str, object]] = []
    total_bytes = 0
    total_verses = 0
    for index, spec in enumerate(specs, start=1):
        names = book_names.get(spec.id)
        if not isinstance(names, dict):
            raise ValueError(f"missing localized book names for {spec.id}")
        expected_books = coverage_books(spec.coverage)
        missing_names = [book for book in expected_books if not names.get(book)]
        if missing_names:
            raise ValueError(
                f"{spec.id}: missing localized names for {missing_names}"
            )
        chapters = load_vpl(spec)
        source, summary = generate_module(spec, chapters, names)
        output = DATA_DIR / f"{spec.module}.rs"
        output.write_text(source, encoding="utf-8", newline="\n")
        summaries.append(summary)
        total_bytes += int(summary["text_bytes"])
        total_verses += int(summary["verses"])
        print(
            f"[{index:02d}/{len(specs):02d}] {spec.id:<18} "
            f"books={summary['books']:2d} chapters={summary['chapters']:4d} "
            f"verses={summary['verses']:5d} bytes={summary['text_bytes']:9d} "
            f"-> {output.relative_to(ROOT)}"
        )

    if not args.no_mod and selected_ids is None:
        (DATA_DIR / "mod.rs").write_text(
            generate_mod_rs(specs), encoding="utf-8", newline="\n"
        )
        manifest = {
            "project": "rust-rewrite-bible",
            "generator": "tools/generate_rust.py",
            "translations": summaries,
            "totals": {
                "translations": len(summaries),
                "text_bytes": total_bytes,
                "verses": total_verses,
            },
        }
        MANIFEST_JSON.write_text(
            json.dumps(manifest, ensure_ascii=False, indent=2) + "\n",
            encoding="utf-8",
            newline="\n",
        )
        print(
            f"Wrote src/data/mod.rs and {MANIFEST_JSON.relative_to(ROOT)}; "
            f"total verses={total_verses}, text_bytes={total_bytes}"
        )


if __name__ == "__main__":
    main()
