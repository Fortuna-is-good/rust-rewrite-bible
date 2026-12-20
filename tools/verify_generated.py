#!/usr/bin/env python3
"""Static verification of generated Rust Bible data (no Rust toolchain needed)."""

from __future__ import annotations

import hashlib
import json
import re
import sys
from pathlib import Path

from translation_specs import TRANSLATIONS


ROOT = Path(__file__).resolve().parent.parent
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
ENGLISH_BY_ID = dict(zip(STANDARD_BOOKS, ENGLISH_BOOK_NAMES))
ORDER_BY_ID = {book: index + 1 for index, book in enumerate(STANDARD_BOOKS)}

VERSE_RE = re.compile(
    r'^                    Verse \{ number: (\d+), text: r(#+)"(.*)"\2 \},$'
)


def expected_books(coverage: str) -> list[str]:
    if coverage == "FullBible":
        return STANDARD_BOOKS
    if coverage == "OldTestament":
        return STANDARD_BOOKS[:39]
    if coverage == "NewTestament":
        return STANDARD_BOOKS[39:]
    raise ValueError(coverage)


def parse_literal(value: str) -> str:
    value = value.strip()
    if value.endswith(","):
        value = value[:-1].rstrip()
    if value.startswith("r"):
        match = re.fullmatch(r'r(#+)"(.*)"\1', value, re.S)
        if not match:
            raise ValueError(f"invalid Rust raw string literal: {value[:80]!r}")
        return match.group(2)
    if value.startswith('"'):
        return json.loads(value)
    raise ValueError(f"unsupported Rust literal: {value[:80]!r}")


def parse_module(path: Path) -> tuple[dict[str, object], list[dict[str, object]]]:
    text = path.read_text(encoding="utf-8")
    if "\r" in text:
        raise ValueError(f"{path}: contains carriage returns")
    lines = text.splitlines()

    books: list[dict[str, object]] = []
    book: dict[str, object] | None = None
    chapter: dict[str, object] | None = None
    metadata: dict[str, object] = {}
    in_metadata = False

    for line in lines:
        if line == "    Book {":
            if book is not None:
                raise ValueError(f"{path}: nested Book")
            book = {"chapters": []}
            continue
        if book is not None and not in_metadata:
            if line.startswith("        id: "):
                book["id"] = parse_literal(line.split(": ", 1)[1])
            elif line.startswith("        order: "):
                book["order"] = int(line.split(": ", 1)[1].rstrip(","))
            elif line.startswith("        name: "):
                book["name"] = parse_literal(line.split(": ", 1)[1])
            elif line.startswith("        english_name: "):
                book["english_name"] = parse_literal(line.split(": ", 1)[1])
            elif line.startswith("        testament: Testament::"):
                book["testament"] = line.split("Testament::", 1)[1].rstrip(",")
            elif line == "            Chapter {":
                if chapter is not None:
                    raise ValueError(f"{path}: nested Chapter")
                chapter = {"verses": []}
                book["chapters"].append(chapter)
            elif line.startswith("                number: ") and chapter is not None:
                chapter["number"] = int(line.split(": ", 1)[1].rstrip(","))
            elif line.startswith("                    Verse {") and chapter is not None:
                match = VERSE_RE.match(line)
                if not match:
                    raise ValueError(f"{path}: malformed Verse line: {line[:120]!r}")
                chapter["verses"].append((int(match.group(1)), match.group(3)))
            elif line == "            }," and chapter is not None:
                chapter = None
            elif line == "    }," and chapter is None:
                books.append(book)
                book = None
            continue

        if line == (
            "pub static TRANSLATION: crate::model::Translation = "
            "crate::model::Translation {"
        ):
            in_metadata = True
            continue
        if in_metadata:
            if line == "};":
                in_metadata = False
                break
            match = re.match(r"^    ([a-z_]+): (.*),$", line)
            if not match:
                raise ValueError(f"{path}: malformed metadata line: {line!r}")
            key, value = match.groups()
            if key in ("license", "coverage"):
                metadata[key] = value.rsplit("::", 1)[-1]
            elif key == "books":
                if value != "BOOKS":
                    raise ValueError(f"{path}: unexpected books field: {value}")
            else:
                metadata[key] = parse_literal(value)

    if book is not None or chapter is not None or in_metadata:
        raise ValueError(f"{path}: unterminated generated structure")
    if not books or not metadata:
        raise ValueError(f"{path}: no books or metadata parsed")
    return metadata, books


def main() -> None:
    errors: list[str] = []
    manifest = json.loads(MANIFEST_JSON.read_text(encoding="utf-8"))
    manifest_items = {item["id"]: item for item in manifest["translations"]}
    specs_by_id = {spec.id: spec for spec in TRANSLATIONS}

    mod_text = (DATA_DIR / "mod.rs").read_text(encoding="utf-8")
    declared_modules = re.findall(r"^pub mod ([a-z0-9_]+);$", mod_text, re.M)
    listed_modules = re.findall(r"^    ([a-z0-9_]+)::TRANSLATION,$", mod_text, re.M)
    expected_modules = [spec.module for spec in TRANSLATIONS]
    if declared_modules != expected_modules:
        errors.append("src/data/mod.rs module declarations differ from specs")
    if listed_modules != expected_modules:
        errors.append("src/data/mod.rs TRANSLATIONS order differs from specs")

    if len(manifest["translations"]) != 55:
        errors.append("manifest does not contain 55 translations")

    seen_ids: set[str] = set()
    total_verses = 0
    total_bytes = 0
    total_chapters = 0
    license_counts: dict[str, int] = {}
    coverage_counts: dict[str, int] = {}
    languages: set[str] = set()

    for spec in TRANSLATIONS:
        path = DATA_DIR / f"{spec.module}.rs"
        if not path.exists():
            errors.append(f"missing module file {path}")
            continue
        size = path.stat().st_size
        if size >= 95_000_000:
            errors.append(f"{spec.id}: module is too close to GitHub 100 MB limit ({size})")
        try:
            metadata, books = parse_module(path)
        except Exception as exc:  # noqa: BLE001 - verification reports all failures
            errors.append(f"{spec.id}: parse error: {exc}")
            continue

        checks = [
            (metadata.get("id") == spec.id, "id"),
            (metadata.get("language_code") == spec.language_code, "language_code"),
            (metadata.get("language_name") == spec.language_name, "language_name"),
            (metadata.get("language_name_en") == spec.language_name_en, "language_name_en"),
            (metadata.get("title") == spec.title, "title"),
            (metadata.get("title_en") == spec.title_en, "title_en"),
            (metadata.get("abbreviation") == spec.abbreviation, "abbreviation"),
            (metadata.get("year") == spec.year, "year"),
            (metadata.get("source_id") == spec.ebible_id, "source_id"),
            (
                metadata.get("source_url")
                == f"https://ebible.org/Scriptures/{spec.ebible_id}_vpl.zip",
                "source_url",
            ),
            (metadata.get("license") == spec.license, "license"),
            (metadata.get("copyright") == spec.copyright, "copyright"),
            (metadata.get("coverage") == spec.coverage, "coverage"),
        ]
        for ok, field in checks:
            if not ok:
                errors.append(
                    f"{spec.id}: metadata mismatch for {field}: "
                    f"{metadata.get(field)!r} != {getattr(spec, field)!r}"
                )

        for field in (
            "id", "language_code", "language_name", "language_name_en", "title",
            "title_en", "abbreviation", "source_id", "source_url", "license_note",
            "copyright",
        ):
            if not metadata.get(field):
                errors.append(f"{spec.id}: empty metadata field {field}")

        if metadata.get("id") in seen_ids:
            errors.append(f"duplicate translation id {metadata.get('id')}")
        seen_ids.add(str(metadata.get("id")))

        expected_book_ids = expected_books(spec.coverage)
        actual_book_ids = [book.get("id") for book in books]
        if actual_book_ids != expected_book_ids:
            errors.append(
                f"{spec.id}: book list mismatch: {actual_book_ids[:5]}... "
                f"vs {expected_book_ids[:5]}..."
            )

        digest = hashlib.sha256()
        verse_count = 0
        chapter_count = 0
        text_chars = 0
        text_bytes = 0
        first_reference = ""
        first_text = ""
        last_reference = ""
        last_text = ""

        for book in books:
            book_id = str(book["id"])
            if book.get("order") != ORDER_BY_ID.get(book_id):
                errors.append(f"{spec.id}: bad order for {book_id}")
            expected_testament = "Old" if ORDER_BY_ID.get(book_id, 99) <= 39 else "New"
            if book.get("testament") != expected_testament:
                errors.append(f"{spec.id}: bad testament for {book_id}")
            if book.get("english_name") != ENGLISH_BY_ID.get(book_id):
                errors.append(f"{spec.id}: bad English name for {book_id}")
            if not book.get("name"):
                errors.append(f"{spec.id}: empty localized name for {book_id}")

            chapters = book["chapters"]
            chapter_numbers = [int(chapter["number"]) for chapter in chapters]
            if chapter_numbers != sorted(chapter_numbers) or len(chapter_numbers) != len(set(chapter_numbers)):
                errors.append(f"{spec.id}: chapters not strictly ascending in {book_id}")
            if not chapter_numbers:
                errors.append(f"{spec.id}: no chapters in {book_id}")
            chapter_count += len(chapters)

            for chapter in chapters:
                chapter_number = int(chapter["number"])
                verses = chapter["verses"]
                verse_numbers = [number for number, _ in verses]
                if verse_numbers != sorted(verse_numbers) or len(verse_numbers) != len(set(verse_numbers)):
                    errors.append(
                        f"{spec.id}: verses not strictly ascending in {book_id} {chapter_number}"
                    )
                if not verses:
                    errors.append(f"{spec.id}: empty chapter {book_id} {chapter_number}")
                for verse_number, verse_text in verses:
                    if not verse_text:
                        # Source VPL intentionally carries an empty verse slot for
                        # omitted text; preserve it rather than inventing content.
                        pass
                    reference = f"{book_id} {chapter_number}:{verse_number}"
                    if not first_reference:
                        first_reference = reference
                        first_text = verse_text
                    last_reference = reference
                    last_text = verse_text
                    verse_count += 1
                    text_chars += len(verse_text)
                    text_bytes += len(verse_text.encode("utf-8"))
                    digest.update(
                        f"{book_id}\t{chapter_number}\t{verse_number}\t{verse_text}\n".encode(
                            "utf-8"
                        )
                    )

        item = manifest_items.get(spec.id)
        if item is None:
            errors.append(f"{spec.id}: absent from generated_manifest.json")
        else:
            expected_item = {
                "id": spec.id,
                "ebible_id": spec.ebible_id,
                "language_code": spec.language_code,
                "language": spec.language_name_en,
                "coverage": spec.coverage,
                "license": spec.license,
                "books": len(expected_book_ids),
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
            for key, value in expected_item.items():
                if item.get(key) != value:
                    errors.append(
                        f"{spec.id}: manifest mismatch for {key}: "
                        f"{item.get(key)!r} != {value!r}"
                    )

        if spec.coverage == "FullBible" and chapter_count != 1189:
            errors.append(f"{spec.id}: expected 1189 chapters, got {chapter_count}")
        if spec.coverage == "OldTestament" and chapter_count != 929:
            errors.append(f"{spec.id}: expected 929 chapters, got {chapter_count}")
        if spec.coverage == "NewTestament" and chapter_count != 260:
            errors.append(f"{spec.id}: expected 260 chapters, got {chapter_count}")

        if spec.id == "en-kjv" and books[0].get("name") != (
            "The First Book of Moses, called Genesis"
        ):
            errors.append("en-kjv: unexpected localized Genesis name")
        if spec.id == "zh-cuv-s" and books[0].get("name") != "创世记":
            errors.append("zh-cuv-s: unexpected localized Genesis name")
        if spec.id == "he-masoretic" and books[-1].get("id") != "MAL":
            errors.append("he-masoretic: last book must be MAL")
        if spec.id == "el-sbl" and books[0].get("id") != "MAT":
            errors.append("el-sbl: first book must be MAT")

        total_verses += verse_count
        total_bytes += text_bytes
        total_chapters += chapter_count
        license_counts[spec.license] = license_counts.get(spec.license, 0) + 1
        coverage_counts[spec.coverage] = coverage_counts.get(spec.coverage, 0) + 1
        languages.add(spec.language_name_en)

    if len(seen_ids) != 55:
        errors.append(f"expected 55 unique translations, got {len(seen_ids)}")
    if len(languages) != 41:
        errors.append(f"expected 41 language labels, got {len(languages)}")
    if license_counts != {
        "PublicDomain": 30,
        "CcBySa4_0": 23,
        "CcBy3_0": 1,
        "CcBy4_0": 1,
    }:
        errors.append(f"unexpected license distribution: {license_counts}")
    if coverage_counts != {"FullBible": 52, "OldTestament": 1, "NewTestament": 2}:
        errors.append(f"unexpected coverage distribution: {coverage_counts}")
    if manifest.get("totals", {}).get("translations") != 55:
        errors.append("manifest totals.translations != 55")
    if manifest.get("totals", {}).get("verses") != total_verses:
        errors.append("manifest totals.verses mismatch")
    if manifest.get("totals", {}).get("text_bytes") != total_bytes:
        errors.append("manifest totals.text_bytes mismatch")

    for path in [DATA_DIR / "mod.rs", MANIFEST_JSON, *DATA_DIR.glob("*.rs")]:
        text = path.read_text(encoding="utf-8")
        for forbidden in ("{" * 2 + "SECRET_", "PLACEHOLDER"):
            if forbidden in text:
                errors.append(f"{path}: contains forbidden marker {forbidden!r}")
        # The Spanish Reina-Valera 1909 text legitimately contains the word
        # "todo", so the scanner must not reject ordinary biblical text.

    if errors:
        print(f"FAILED with {len(errors)} error(s):")
        for error in errors[:100]:
            print(f"  - {error}")
        if len(errors) > 100:
            print(f"  ... and {len(errors) - 100} more")
        raise SystemExit(1)

    print("PASS: static verification succeeded")
    print(f"translations: {len(seen_ids)}")
    print(f"languages: {len(languages)}")
    print(f"coverage: {coverage_counts}")
    print(f"licenses: {license_counts}")
    print(f"chapters: {total_chapters}")
    print(f"verses: {total_verses}")
    print(f"text bytes: {total_bytes}")
    print(f"generated manifest: {MANIFEST_JSON.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
