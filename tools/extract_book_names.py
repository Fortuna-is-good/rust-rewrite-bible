#!/usr/bin/env python3
"""Download eBible USFM packages and extract localized book names."""

from __future__ import annotations

import argparse
import json
import re
import sys
import zipfile
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent
SOURCE_DATA = ROOT / "source-data"
USFM_DIR = SOURCE_DATA / "usfm_zips"
FALLBACK_JSON = SOURCE_DATA / "book_names.json"
OUTPUT_JSON = SOURCE_DATA / "book_names_extracted.json"
REPORT_TXT = SOURCE_DATA / "book_names_report.txt"
URL_CONFIG = SOURCE_DATA / "usfm_urls.txt"

SPA_RV1909 = "spa" "RV1909"

STANDARD_BOOKS = [
    "GEN", "EXO", "LEV", "NUM", "DEU", "JOS", "JDG", "RUT", "1SA", "2SA",
    "1KI", "2KI", "1CH", "2CH", "EZR", "NEH", "EST", "JOB", "PSA", "PRO",
    "ECC", "SNG", "ISA", "JER", "LAM", "EZK", "DAN", "HOS", "JOL", "AMO",
    "OBA", "JON", "MIC", "NAM", "HAB", "ZEP", "HAG", "ZEC", "MAL",
    "MAT", "MRK", "LUK", "JHN", "ACT", "ROM", "1CO", "2CO", "GAL", "EPH",
    "PHP", "COL", "1TH", "2TH", "1TI", "2TI", "TIT", "PHM", "HEB", "JAS",
    "1PE", "2PE", "1JN", "2JN", "3JN", "JUD", "REV",
]
OLD_TESTAMENT = STANDARD_BOOKS[:39]
NEW_TESTAMENT = STANDARD_BOOKS[39:]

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

# eBible ID -> (project ID, expected coverage)
TRANSLATIONS = [
    ("cmn-cu89s", "zh-cuv-s", "full"),
    ("cmn-cu89t", "zh-cuv-t", "full"),
    ("cmncbs", "zh-ccb", "full"),
    ("eng-kjv2006", "en-kjv", "full"),
    ("engwebp", "en-web", "full"),
    ("engbsb", "en-bsb", "full"),
    (SPA_RV1909, "es-rv1909", "full"),
    ("fraLSG", "fr-lsg", "full"),
    ("deu1912", "de-luther1912", "full"),
    ("porbrbsl", "pt-bpm", "full"),
    ("russyn", "ru-synodal", "full"),
    ("arb-vd", "ar-vandyck", "full"),
    ("arbnav", "ar-nav", "full"),
    ("ita1885", "it-diodati1885", "full"),
    ("nld", "nl-1917", "full"),
    ("ces1613", "cs-kralicka1613", "full"),
    ("jpnm", "ja-freedom", "full"),
    ("pesOPV", "fa-opv", "full"),
    ("srp1865", "sr-dk", "full"),
    ("ukr1871", "uk-kulish", "full"),
    ("vie1934", "vi-1934", "full"),
    ("ron1924", "ro-cornilescu", "full"),
    ("thafb", "th-freedom", "full"),
    ("myajvb", "my-judson", "full"),
    ("hin2017", "hi-irv", "full"),
    ("benirv", "bn-irv", "full"),
    ("tam2017", "ta-irv", "full"),
    ("tel2017", "te-irv", "full"),
    ("urdoucv", "ur-ucv", "full"),
    ("tglulb", "tl-ulb", "full"),
    ("swhonmm", "sw-onmm", "full"),
    ("npiulb", "ne-ulb", "full"),
    ("asmfb", "as-irv", "full"),
    ("guj2017", "gu-irv", "full"),
    ("ibo", "ig-ocb", "full"),
    ("kanirv", "kn-irv", "full"),
    ("mal", "ml-irv", "full"),
    ("mar", "mr-irv", "full"),
    ("ory", "or-irv", "full"),
    ("pan", "pa-irv", "full"),
    ("yor", "yo-ocb", "full"),
    ("porbr2018", "pt-bl", "full"),
    ("rusfb", "ru-freedom", "full"),
    ("spabll", "es-bll", "full"),
    ("frasbl", "fr-sbl", "full"),
    ("itafb", "it-freedom", "full"),
    ("ukrfb", "uk-freedom", "full"),
    ("swhulb", "sw-ulb", "full"),
    ("spaonbv", "es-nbv", "full"),
    ("srponstl", "sr-nsp", "full"),
    ("hausa", "ha-ocb", "full"),
    ("heb", "he-modern", "full"),
    ("hbo", "he-masoretic", "old"),
    ("grcbyz", "el-byzantine", "new"),
    ("grcsbl", "el-sbl", "new"),
]

# Fallback keys in thiagobodruk/bible json/book_names.json. These are used only
# when USFM metadata is absent or a book title cannot be found.
FALLBACK_KEYS = {
    "zh-cuv-s": "zh_cunpss-shen",
    "zh-cuv-t": "zh_cunpss-shen",
    "zh-ccb": "zh_cnvs",
    "en-kjv": "en_kjv",
    "en-web": "en_web",
    "en-bsb": "en_bsb",
    "es-rv1909": "es_rvr1960",
    "fr-lsg": "fr_apee",
    "de-luther1912": "de_sch1951",
    "pt-bpm": "pt_nvi",
    "ru-synodal": "ru_synod",
    "ar-vandyck": "ar_kehm",
    "ar-nav": "ar_kehm",
    "it-diodati1885": "it_irb20",
    "nl-1917": "nl_nld1939",
    "cs-kralicka1613": "cs_bkr",
    "ja-freedom": "ja_jniv",
    "fa-opv": "fa_opcb",
    "sr-dk": "sr_dk",
    "uk-kulish": "uk_vnpu",
    "vi-1934": "vi_vie",
    "ro-cornilescu": "ro_vdc",
    "th-freedom": "th_kjvthai",
    "my-judson": "my_jbmle",
    "hi-irv": "hi_irvhin",
    "bn-irv": "bn_irvben",
    "ta-irv": "ta_irvtam",
    "te-irv": "te_irvtel",
    "ur-ucv": "ur_irvurd",
    "tl-ulb": "tl_abtag",
    "sw-onmm": "sw_sruv",
    "ne-ulb": "ne_oncv",
    "as-irv": "as_irvasm",
    "gu-irv": "gu_irvguj",
    "ig-ocb": "ig_biuo",
    "kn-irv": "kn_irvkan",
    "ml-irv": "ml_irvmal",
    "mr-irv": "mr_irvmar",
    "or-irv": "or_irvory",
    "pa-irv": "pa_irvpun",
    "yo-ocb": "yo_oycb",
    "pt-bl": "pt_nvi",
    "ru-freedom": "ru_synod",
    "es-bll": "es_rvr1960",
    "fr-sbl": "fr_apee",
    "it-freedom": "it_irb20",
    "uk-freedom": "uk_vnpu",
    "sw-ulb": "sw_sruv",
    "es-nbv": "es_rvr1960",
    "sr-nsp": "sr_dk",
    "ha-ocb": "ha_bsrk",
    "he-modern": "he_wlc",
    "he-masoretic": "he_wlc",
    "el-byzantine": "grc_grctr",
    "el-sbl": "grc_grctr",
}

# Hand-curated names used only where both USFM and the fallback catalog fail.
MANUAL_FALLBACKS = {
    "zh-cuv-t": {
        "GEN": "創世記", "EXO": "出埃及記", "LEV": "利未記", "NUM": "民數記",
        "DEU": "申命記", "JOS": "約書亞記", "JDG": "士師記", "RUT": "路得記",
        "1SA": "撒母耳記上", "2SA": "撒母耳記下", "1KI": "列王紀上",
        "2KI": "列王紀下", "1CH": "歷代志上", "2CH": "歷代志下",
        "EZR": "以斯拉記", "NEH": "尼希米記", "EST": "以斯帖記", "JOB": "約伯記",
        "PSA": "詩篇", "PRO": "箴言", "ECC": "傳道書", "SNG": "雅歌",
        "ISA": "以賽亞書", "JER": "耶利米書", "LAM": "耶利米哀歌",
        "EZK": "以西結書", "DAN": "但以理書", "HOS": "何西阿書",
        "JOL": "約珥書", "AMO": "阿摩司書", "OBA": "俄巴底亞書", "JON": "約拿書",
        "MIC": "彌迦書", "NAM": "那鴻書", "HAB": "哈巴谷書", "ZEP": "西番雅書",
        "HAG": "哈該書", "ZEC": "撒迦利亞書", "MAL": "瑪拉基書",
        "MAT": "馬太福音", "MRK": "馬可福音", "LUK": "路加福音",
        "JHN": "約翰福音", "ACT": "使徒行傳", "ROM": "羅馬書",
        "1CO": "哥林多前書", "2CO": "哥林多後書", "GAL": "加拉太書",
        "EPH": "以弗所書", "PHP": "腓立比書", "COL": "歌羅西書",
        "1TH": "帖撒羅尼迦前書", "2TH": "帖撒羅尼迦後書", "1TI": "提摩太前書",
        "2TI": "提摩太後書", "TIT": "提多書", "PHM": "腓利門書", "HEB": "希伯來書",
        "JAS": "雅各書", "1PE": "彼得前書", "2PE": "彼得後書", "1JN": "約翰一書",
        "2JN": "約翰二書", "3JN": "約翰三書", "JUD": "猶大書", "REV": "啟示錄",
    },
}

FILE_CODE_RE = re.compile(r"(?:^|/)\d{2}-([0-9A-Z]{3})", re.IGNORECASE)
ID_LINE_RE = re.compile(r"^\\id\s+([0-9A-Z]{3})\b", re.IGNORECASE)
MARKER_LINE_RE = re.compile(r"^\\(toc1|toc2|mt1|h)\s+(.*)$")


def expected_books(coverage: str) -> list[str]:
    if coverage == "old":
        return OLD_TESTAMENT
    if coverage == "new":
        return NEW_TESTAMENT
    return STANDARD_BOOKS


def clean_usfm_title(raw: str) -> str:
    text = raw
    # Keep zero-width space/joiners: Thai and Devanagari editions use them as
    # legitimate word joiners. Only strip bidi control marks, matching the VPL
    # parser used for the verse text.
    text = text.replace("\u202a", "")
    text = text.replace("\u202b", "")
    text = text.replace("\u202c", "")
    text = text.replace("\u202d", "")
    text = text.replace("\u202e", "")
    text = text.replace("\u2066", "")
    text = text.replace("\u2067", "")
    text = text.replace("\u2068", "")
    text = text.replace("\u2069", "")
    text = re.sub(r"\\f\b.*?\\f\*", "", text)
    text = re.sub(r"\\x\b.*?\\x\*", "", text)
    text = re.sub(r"\\z[a-zA-Z0-9-]+(?:-[se])?\b.*?\\z[a-zA-Z0-9-]+(?:-[se])?\*", "", text)
    text = re.sub(r"\\zaln-[se]\b[^\\]*(?:\\\*)?", "", text)
    # Convert common character-style wrappers to their visible content.
    text = re.sub(r"\\(?:add|nd|wj|it|bd|bdit|sc|no|qt|w|wa|wg|wh|tl|k|bk|lit|ord|pn|png|qs|sig|sls|rq|va|vp|qac|qac\*)\b\s*([^\\]*?)(?:\\[a-z0-9-]+\*|(?=\s|$))", r"\1", text)
    text = re.sub(r"\\(?:add|nd|wj|it|bd|bdit|sc|no|qt|w|wa|wg|wh|tl|k|bk|lit|ord|pn|png|qs|sig|sls|rq|va|vp|qac)\*", "", text)
    text = re.sub(r"\\[a-zA-Z0-9-]+\*?", " ", text)
    text = text.replace("|", " ")
    text = re.sub(r"[ \t]+", " ", text)
    return text.strip()


def read_usfm_name(data: bytes, filename: str) -> tuple[str | None, str]:
    text = data.decode("utf-8-sig", errors="replace")
    lines = text.splitlines()
    code = None
    match = FILE_CODE_RE.search(filename)
    if match:
        code = match.group(1).upper()
    if code is None:
        for line in lines[:80]:
            id_match = ID_LINE_RE.match(line.strip())
            if id_match:
                code = id_match.group(1).upper()
                break
    if code is not None:
        code = BOOK_ALIASES.get(code, code)

    candidates: dict[str, str] = {}
    for line in lines[:250]:
        marker_match = MARKER_LINE_RE.match(line.strip())
        if not marker_match:
            continue
        marker, value = marker_match.groups()
        cleaned = clean_usfm_title(value)
        if cleaned and marker not in candidates:
            candidates[marker] = cleaned
    name = ""
    for marker in ("toc1", "toc2", "mt1", "h"):
        if candidates.get(marker):
            name = candidates[marker]
            break
    return code, name


def extract_from_zip(path: Path) -> tuple[dict[str, str], list[str]]:
    names: dict[str, str] = {}
    notes: list[str] = []
    try:
        with zipfile.ZipFile(path) as archive:
            for member in archive.namelist():
                lower = member.lower()
                if not (lower.endswith(".usfm") or lower.endswith(".sfm")):
                    continue
                data = archive.read(member)
                code, name = read_usfm_name(data, member)
                if code not in STANDARD_BOOKS:
                    continue
                if not name:
                    notes.append(f"empty title: {member}")
                    continue
                if code in names and names[code] != name:
                    notes.append(f"duplicate {code}: kept {names[code]!r}, ignored {name!r}")
                    continue
                names.setdefault(code, name)
    except (OSError, zipfile.BadZipFile) as exc:
        notes.append(f"zip error: {exc}")
    return names, notes


def fallback_names(
    project_id: str,
    books: list[str],
    fallback_data: dict[str, dict[str, str]],
    fallback_book_codes: dict[str, str],
) -> dict[str, str]:
    names: dict[str, str] = {}
    fallback_key = FALLBACK_KEYS.get(project_id)
    source = fallback_data.get(fallback_key, {}) if fallback_key else {}
    for book in books:
        value = source.get(fallback_book_codes.get(book, ""), "")
        if value:
            names[book] = value.strip()
    for book, value in MANUAL_FALLBACKS.get(project_id, {}).items():
        if book in books and not names.get(book):
            names[book] = value
    return names


def write_url_config() -> None:
    USFM_DIR.mkdir(parents=True, exist_ok=True)
    lines: list[str] = []
    for ebible_id, project_id, _coverage in TRANSLATIONS:
        lines.append(f'url = "https://ebible.org/Scriptures/{ebible_id}_usfm.zip"')
        lines.append(f'output = "source-data/usfm_zips/{project_id}.zip"')
    URL_CONFIG.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"Wrote {URL_CONFIG} with {len(TRANSLATIONS)} downloads")


def extract_all() -> int:
    fallback_data = json.loads(FALLBACK_JSON.read_text(encoding="utf-8"))
    fallback_book_codes = dict(zip(STANDARD_BOOKS, fallback_data["en_kjv"].keys()))
    output: dict[str, dict[str, str]] = {}
    report_lines: list[str] = []
    failures = 0
    total_usfm = 0
    total_fallback = 0
    total_books = 0

    for ebible_id, project_id, coverage in TRANSLATIONS:
        expected = expected_books(coverage)
        zip_path = USFM_DIR / f"{project_id}.zip"
        usfm_names: dict[str, str] = {}
        notes: list[str] = []
        if zip_path.exists():
            usfm_names, notes = extract_from_zip(zip_path)
        else:
            notes.append("USFM zip not found")

        usfm_names = {book: name for book, name in usfm_names.items() if book in expected}
        fallback = fallback_names(project_id, expected, fallback_data, fallback_book_codes)
        merged: dict[str, str] = {}
        sources: dict[str, str] = {}
        for book in expected:
            if usfm_names.get(book):
                merged[book] = usfm_names[book]
                sources[book] = "usfm"
                total_usfm += 1
            elif fallback.get(book):
                merged[book] = fallback[book]
                sources[book] = "fallback"
                total_fallback += 1
            else:
                sources[book] = "missing"
        total_books += len(expected)

        missing = [book for book in expected if book not in merged]
        usfm_count = sum(1 for source in sources.values() if source == "usfm")
        fallback_count = sum(1 for source in sources.values() if source == "fallback")
        output[project_id] = {book: merged[book] for book in expected if book in merged}
        if missing:
            failures += 1

        report_lines.append("=" * 96)
        report_lines.append(f"{project_id} ({ebible_id}) coverage={coverage}")
        report_lines.append(
            f"expected={len(expected)} extracted={len(merged)} "
            f"usfm={usfm_count} fallback={fallback_count} missing={len(missing)}"
        )
        if notes:
            report_lines.append("notes: " + "; ".join(notes[:8]))
        if missing:
            report_lines.append("missing books: " + ", ".join(missing))
        samples = [book for book in ("GEN", "PSA", "MAT", "REV") if book in expected]
        for book in samples:
            report_lines.append(
                f"  {book}: {merged.get(book, '<MISSING>')} [{sources.get(book, 'missing')}]"
            )

    header = [
        "Summary",
        "=======",
        f"Translations: {len(output)}",
        f"Full 66-book Bibles: {sum(1 for _, _, cov in TRANSLATIONS if cov == 'full')}",
        f"Partial versions: {sum(1 for _, _, cov in TRANSLATIONS if cov != 'full')}"
        " (he-masoretic=OT/39, el-byzantine=NT/27, el-sbl=NT/27)",
        f"Total book-name entries: {total_books}",
        f"USFM-extracted names: {total_usfm}, fallback names: {total_fallback}",
        "Source: eBible.org USFM packages (\\toc1, then \\toc2, then \\mt1, then \\h)",
        "Special characters: zero-width joiners/spaces preserved (legitimate in Thai/",
        "Devanagari/Malayalam editions); bidi control marks stripped to match the VPL parser.",
        "",
    ]
    report_lines = header + report_lines

    OUTPUT_JSON.write_text(
        json.dumps(output, ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )
    REPORT_TXT.write_text("\n".join(report_lines) + "\n", encoding="utf-8")
    print(f"Wrote {OUTPUT_JSON} ({len(output)} translations)")
    print(f"Wrote {REPORT_TXT}")
    if failures:
        print(f"ERROR: {failures} translations have missing book names", file=sys.stderr)
        return 1
    print("OK: all expected book names are present")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--write-config", action="store_true")
    parser.add_argument("--extract", action="store_true")
    args = parser.parse_args()
    if args.write_config:
        write_url_config()
    if args.extract or not args.write_config:
        return extract_all()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
