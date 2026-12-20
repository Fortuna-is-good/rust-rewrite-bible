#!/usr/bin/env python3
"""Generate NOTICE.md directly from translation_specs.py and the generated manifest.

Keeping a single source of truth prevents NOTICE.md from drifting away from the
embedded data: language labels, coverage, and license counts all come from the
same curated specs that generate the Rust data modules.
"""

from __future__ import annotations

import json
import sys
from collections import Counter, OrderedDict
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(Path(__file__).resolve().parent))

from translation_specs import TRANSLATIONS, TranslationSpec  # noqa: E402


MANIFEST = ROOT / "tools" / "generated_manifest.json"
OUTPUT = ROOT / "NOTICE.md"

LICENSE_LABELS = {
    "PublicDomain": "Public Domain",
    "CcBy4_0": "CC BY 4.0",
    "CcBy3_0": "CC BY 3.0 Brazil",
    "CcBySa4_0": "CC BY-SA 4.0",
}

COVERAGE_LABELS = {
    "FullBible": "Full Bible (Old and New Testaments, 66 books)",
    "OldTestament": "Old Testament only (39 books)",
    "NewTestament": "New Testament only (27 books)",
}

ATTRIBUTIONS: "OrderedDict[str, str]" = OrderedDict(
    [
        ("zh-cuv-s", "Public Domain. Digitized and distributed by eBible.org."),
        ("zh-cuv-t", "Public Domain. Digitized and distributed by eBible.org."),
        (
            "zh-ccb",
            "Copyright © 1979, 2005, 2007, 2011, 2022 Biblica, Inc. "
            "Biblica® trademark retained.",
        ),
        (
            "en-kjv",
            "Public Domain outside the United Kingdom. Text courtesy of the "
            "Crosswire Bible Society and eBible.org.",
        ),
        (
            "en-web",
            "Public Domain. \"World English Bible\" is a trademark of eBible.org.",
        ),
        ("en-bsb", "Public Domain. Contributor: BSB Publishing, LLC."),
        (
            "es-rv1909",
            "Public Domain. Translation by Casiodoro de Reina and Cipriano de Valera.",
        ),
        ("fr-lsg", "Public Domain. Translation by Louis Segond."),
        ("de-luther1912", "Public Domain. Translation by Martin Luther."),
        (
            "pt-bpm",
            "Public Domain community draft translation.",
        ),
        ("ru-synodal", "Public Domain. Russian Synodal Translation."),
        (
            "ar-vandyck",
            "Public Domain. Translation by the Syrian Mission; contributor: "
            "American Bible Society.",
        ),
        (
            "ar-nav",
            "Copyright © 1988, 1997, 2012 Biblica, Inc. "
            "Biblica® trademark retained.",
        ),
        (
            "it-diodati1885",
            "Public Domain. Translation by Giovanni Diodati; contributor: "
            "United Bible Societies.",
        ),
        ("nl-1917", "Public Domain. Dutch Bible 1917."),
        (
            "cs-kralicka1613",
            "Public Domain. Translation by Jan Blahoslav and colleagues.",
        ),
        ("ja-freedom", "Public Domain community draft translation."),
        ("fa-opv", "Public Domain. Old Persian Version."),
        (
            "sr-dk",
            "Public Domain. Translation by Vuk Karadžić and Đura Daničić.",
        ),
        (
            "uk-kulish",
            "Public Domain. Translation by Panteleimon Kulish; contributors: "
            "Ivan Semenovych Nechui-Levytsky and Ivan Pavlovych Puluj.",
        ),
        (
            "vi-1934",
            "Public Domain. Translation by William Cadman; contributor: "
            "Christian and Missionary Alliance.",
        ),
        (
            "ro-cornilescu",
            "Public Domain. Translation by Dumitru Cornilescu.",
        ),
        ("th-freedom", "Public Domain community draft translation."),
        (
            "my-judson",
            "Public Domain. Translation by Adoniram Judson.",
        ),
        (
            "he-modern",
            "Public Domain. Translation by Franz Delitzsch (1813–1890).",
        ),
        ("he-masoretic", "Public Domain. Masoretic Text."),
        (
            "el-byzantine",
            "Public Domain. 1904 Patriarchal Greek New Testament.",
        ),
    ]
)

DOOR43 = "Door43 World Missions Community"
BSCS = "Bridge Connectivity Solutions Pvt. Ltd."


def attribution_for(spec: TranslationSpec) -> str:
    explicit = ATTRIBUTIONS.get(spec.id)
    if explicit:
        return explicit
    if spec.license == "PublicDomain":
        if spec.coverage != "FullBible":
            return "Public Domain."
        return f"Public Domain ({spec.title_en})."
    return spec.copyright


def is_biblica(spec: TranslationSpec) -> bool:
    return (
        "Biblica, Inc." in attribution_for(spec)
        or "Biblica®" in spec.title
        or "Biblica®" in spec.title_en
        or (
            "Biblica®" in (spec.note or "")
            and "Society of Biblical Literature" not in attribution_for(spec)
        )
    )


def biblica_note(spec: TranslationSpec) -> str | None:
    if is_biblica(spec):
        return (
            "Biblica® trademark retained; the text is redistributed "
            "unmodified, as required by the license."
        )
    return None


def extra_note(spec: TranslationSpec) -> str | None:
    notes = []
    biblica = biblica_note(spec)
    if biblica:
        notes.append(biblica)
    if spec.note:
        notes.append(spec.note)
    if spec.id == "en-kjv":
        notes.append(
            "Printing rights inside the United Kingdom remain subject to the "
            "Crown's letters patent."
        )
    if spec.id == "en-web":
        notes.append(
            "A modified text may not be called the World English Bible."
        )
    return " ".join(notes) if notes else None


def load_manifest() -> dict[str, dict]:
    if not MANIFEST.exists():
        raise SystemExit(
            f"{MANIFEST} missing; run tools/generate_rust.py before build_notice.py"
        )
    payload = json.loads(MANIFEST.read_text(encoding="utf-8"))
    return {item["id"]: item for item in payload["translations"]}


def source_url(spec: TranslationSpec) -> str:
    return f"https://ebible.org/Scriptures/{spec.ebible_id}_vpl.zip"


def build_markdown(manifest: dict[str, dict]) -> str:
    license_counts = Counter(spec.license for spec in TRANSLATIONS)
    coverage_counts = Counter(spec.coverage for spec in TRANSLATIONS)
    languages = OrderedDict[str, list[TranslationSpec]]()
    for spec in TRANSLATIONS:
        languages.setdefault(spec.language_name_en, []).append(spec)

    lines: list[str] = []
    add = lines.append

    add("# NOTICE — Copyrights, Licenses, and Attribution")
    add("")
    add(
        f"Generated by `tools/build_notice.py` from `tools/translation_specs.py` and `tools/generated_manifest.json`. "
        "Edit those files, then re-run the generator; do not edit this file by hand."
    )
    add("")
    add("## Scope of licenses")
    add("")
    add(
        "- The MITNC-1.0 license in [`LICENSE`](LICENSE) applies **only** to the "
        "Rust program code, the build and verification tooling, and the original "
        "project documentation. `LICENSE` is the upstream text with only the "
        "copyright line changed, as upstream instructs; the unmodified upstream "
        "copy is at [`LICENSES/MITNC-1.0.txt`](LICENSES/MITNC-1.0.txt)."
    )
    add(
        "- `Cargo.toml` uses `license-file = \"LICENSE\"` rather than a `license` "
        "field, as the upstream MITNC-1.0 instructions recommend for Cargo."
    )
    add(
        "- MITNC-1.0 is MIT plus a \"No Claude\" exclusion: it grants no rights to "
        "Anthropic, PBC, its affiliates, or automated systems operating for them. "
        "It is therefore source-available rather than OSI-approved open source."
    )
    add(
        "- The MITNC-1.0 license does **not** apply to any Bible text. Every "
        "translation keeps its own license, listed per translation below and in "
        "the metadata embedded in `src/data/`."
    )
    add(
        "- Public Domain texts are not protected by copyright. Creative Commons "
        "texts continue to be redistributed under their original licenses."
    )
    add(
        "- SPDX expression for the repository as a whole: "
        "`LicenseRef-MITNC-1.0 AND CC-BY-SA-4.0 AND CC-BY-4.0 AND LicenseRef-CC-BY-3.0-BR`. "
        "Full texts live in [`LICENSES/`](LICENSES)."
    )
    add("")
    add("## Collection summary")
    add("")
    add(f"- Translations: **{len(TRANSLATIONS)}**")
    add(f"- Language labels: **{len(languages)}**")
    add(
        "- Full Bibles (Old and New Testament, 66 books): "
        f"**{coverage_counts['FullBible']}**"
    )
    add(
        f"- Old Testament only: **{coverage_counts['OldTestament']}** "
        "(Masoretic Hebrew, 39 books)"
    )
    add(
        f"- New Testament only: **{coverage_counts['NewTestament']}** "
        "(Byzantine Greek and SBL Greek, 27 books each)"
    )
    for key in ("PublicDomain", "CcBySa4_0", "CcBy4_0", "CcBy3_0"):
        add(f"- {LICENSE_LABELS[key]}: **{license_counts[key]}**")
    add("")
    add("## Changes made to the source texts")
    add("")
    add(
        "- Texts come from eBible.org VPL (Verse Per Line) archives. Verse wording, "
        "punctuation, bracketed supplied words such as `[be]`, and paragraph "
        "markers such as `¶` are preserved verbatim."
    )
    add(
        "- The `BOOK C:V` reference prefix is converted into structured Rust data "
        "instead of being repeated inside every string."
    )
    add(
        "- Unicode bidirectional control characters that the source uses only to "
        "render the reference prefix are removed; no visible character changes."
    )
    add(
        "- Empty verse-number slots present in the source (verses the translation "
        "omits, for example Luke 17:36 in `en-web`) are preserved as empty strings "
        "rather than filled in with invented text."
    )
    add(
        "- Localized book titles come from the USFM metadata (`\\toc1`, then "
        "`\\toc2`, `\\mt1`, `\\h`) of the same translation, so `list`/`books` show "
        "each edition's own naming."
    )
    add(
        "- No translation has been reworded, corrected, or normalized. Any future "
        "modification must follow that translation's license, including removing "
        "the Biblica® trademark from derivatives of Biblica® texts "
        "and documenting the changes."
    )
    add("")
    add("## Translations by language")
    add("")
    add("| Language | ID | Edition | Coverage | Books | License |")
    add("| --- | --- | --- | --- | --- | --- |")
    for name in sorted(languages):
        for spec in languages[name]:
            item = manifest[spec.id]
            add(
                f"| {name} | `{spec.id}` | {spec.title_en} | "
                f"{spec.coverage} | {item['books']} | {LICENSE_LABELS[spec.license]} |"
            )
    add("")
    add("## Per-translation details")
    add("")
    for spec in TRANSLATIONS:
        item = manifest[spec.id]
        add(f"### `{spec.id}` — {spec.title}")
        add("")
        add(f"- **English title:** {spec.title_en}")
        add(
            f"- **Language:** {spec.language_name_en} "
            f"({spec.language_name}, `{spec.language_code}`)"
        )
        add(f"- **Abbreviation:** {spec.abbreviation}")
        add(f"- **Year:** {spec.year}")
        add(f"- **Coverage:** {COVERAGE_LABELS[spec.coverage]}")
        add(
            f"- **Size:** {item['books']} books, {item['chapters']} chapters, "
            f"{item['verses']} verses"
        )
        add(f"- **License:** {LICENSE_LABELS[spec.license]}")
        add(f"- **Copyright / attribution:** {attribution_for(spec)}")
        add(
            f"- **Source:** [{spec.ebible_id}]({source_url(spec)}) "
            "(eBible.org VPL)"
        )
        note = extra_note(spec)
        if note:
            add(f"- **Notes:** {note}")
        add("")
    add("## Biblica® notice")
    add("")
    affected = [spec.id for spec in TRANSLATIONS if biblica_note(spec)]
    add(
        "All Biblica® editions listed above are works distributed "
        "under CC BY-SA 4.0. For these works:"
    )
    add("")
    add(
        "- \"Biblica®\" is a trademark registered in the United States "
        "Patent and Trademark Office by Biblica, Inc., used here with "
        "permission."
    )
    add(
        "- These texts are redistributed **unmodified**, and the Biblica® "
        "trademark is kept intact as the license requires."
    )
    add(
        "- If you modify or translate any Biblica® text, you must remove "
        "the Biblica® trademark, state the changes you made, and attribute "
        "the original work: \"The original work by Biblica, Inc. is "
        "available for free at www.biblica.com and open.biblica.com.\""
    )
    add(f"- Affected stable IDs: {', '.join(f'`{item}`' for item in affected)}.")
    add("")
    add("## Source packages that contain extra canonical books")
    add("")
    extra = [spec.id for spec in TRANSLATIONS if "deuterocanonical" in spec.note]
    add(
        "The eBible packages for "
        + ", ".join(f"`{item}`" for item in extra)
        + " also contain deuterocanonical books. This project embeds only the "
        "standard 66-book Protestant canon; that is a scope decision, not a text "
        "modification."
    )
    add("")
    add("## Third-party license texts")
    add("")
    add("- [`LICENSES/CC-BY-SA-4.0.txt`](LICENSES/CC-BY-SA-4.0.txt)")
    add("- [`LICENSES/CC-BY-4.0.txt`](LICENSES/CC-BY-4.0.txt)")
    add(
        "- [`LICENSES/CC-BY-3.0-BR.txt`](LICENSES/CC-BY-3.0-BR.txt) "
        "(Portuguese legal code of Attribution 3.0 Brazil)"
    )
    add("")
    add("## Disclaimer")
    add("")
    add(
        "Bible texts are provided \"as is\", without warranty of any kind. "
        "Rights holders may contact the maintainers with attribution or "
        "takedown requests."
    )
    add("")
    return "\n".join(lines)


def main() -> None:
    manifest = load_manifest()
    if len(TRANSLATIONS) != 55:
        raise SystemExit(f"expected 55 translations, got {len(TRANSLATIONS)}")
    if len({spec.id for spec in TRANSLATIONS}) != 55:
        raise SystemExit("duplicate stable IDs in translation_specs.py")
    missing = [spec.id for spec in TRANSLATIONS if spec.id not in manifest]
    if missing:
        raise SystemExit(f"manifest missing translations: {missing}")
    OUTPUT.write_text(build_markdown(manifest), encoding="utf-8", newline="\n")
    print(f"wrote {OUTPUT}")
    print(f"translations={len(TRANSLATIONS)} languages={len({s.language_name_en for s in TRANSLATIONS})}")
    for name, count in sorted(Counter(s.license for s in TRANSLATIONS).items()):
        print(f"license {LICENSE_LABELS[name]}: {count}")


if __name__ == "__main__":
    main()
