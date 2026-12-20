# Rust 重写圣经

**Rust Rewrite Bible** · **English** | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md)

[![License: MITNC-1.0](https://img.shields.io/badge/License-MITNC--1.0-red.svg)](https://github.com/the-shop/mitnc/blob/main/LICENSE)

> The Bible has survived empires, schisms, printing presses, and at least one
> edition with a really unfortunate comma. It has never had a `Cargo.toml`.
> We are fixing that, because the internet has apparently decided that every
> legacy system must be rewritten in Rust.

A dependency-free Rust library and command-line reader for the Christian Bible:
**55 translations across 41 language labels**, Old and New Testaments included.
The text is not translated into Rust. It is stored as Rust source, indexed by
Rust, and readable without compiling anything.

## The rewrite nobody requested

Let us be honest about the genre. "Rewrite it in Rust" has become the internet's
universal response to software it does not understand, maintain, or feel like
reading. Usually the announcement arrives before the benchmark, the benchmark
before the tests, and the tests before anyone notices that the original program
was a shell script.

This project follows the tradition, but with a twist: the text is the point. We
are not rewriting Scripture to make it memory-safe. Scripture was never the
unsafe part. Rust is here to hold the data, parse references, search the corpus,
and give the command line something useful to do.

The Bible is also the least suitable candidate for a hype-driven rewrite: it is
enormous, multilingual, legally complicated, and edited by committees across
centuries. There is no semver. There is no changelog. There are, however, 55
editions, 63,277 chapters, and 1,654,038 verse entries, all of which need to
survive a `cargo` build without being reworded by an enthusiastic intern.

So this is not "the Bible, but fast." It is the Bible, kept as close to the
source as the source licenses allow, with a Rust API around it. The borrow
checker is not a theologian.

## The honest inventory

- **55 translations, 41 language labels**
- **52 complete 66-book Bibles**, **1 Old Testament** (Masoretic Hebrew, 39 books), and **2 New Testaments** (Byzantine Greek and SBL Greek, 27 books each)
- **63,277 chapters** and **1,654,038 verse entries** across all embedded editions
- **334,763,880 bytes** of UTF-8 scripture text stored as `&'static str` data
- **30 Public Domain**, **23 CC BY-SA 4.0**, **1 CC BY 4.0**, **1 CC BY 3.0 Brazil** texts
- **Zero crate dependencies**, standard library only, `#![forbid(unsafe_code)]`
- Deterministic generation tooling, per-translation SHA-256 hashes, and static data verification

The largest generated Rust module is about 14.5 MB, and the complete `src/` tree
is about 443 MB. That is large enough to make a code-review tool sweat, but still
small enough for GitHub, and it avoids Git LFS and compiled artifacts. The
repository is deliberately source-first: you can audit the text before you build
the program that reads it.

## Rust is not a human language

This has to be said because "rewrite the Bible in Rust" sounds like a translation
project. It is not. The 55 editions remain in their human languages: Hebrew,
Greek, Chinese, English, Arabic, Tamil, Swahili, and so on. Rust is the storage
and query layer, not a replacement for the words.

Each edition is represented as a static data tree:

`Translation -> Book -> Chapter -> Verse`

Every verse keeps its original human-language text as a Rust string slice,
alongside structured canonical book IDs (`GEN` through `REV`) and chapter/verse
numbers. This makes the same multilingual corpus readable, searchable,
comparable, and verifiable from Rust without a database, network connection, or
runtime dependency. The data is old. The access layer is new. That is the whole
trick.

## Quick start without compiling

You do not need a toolchain to read this repository. That is not a humblebrag;
it is a deliberate design choice, because a Bible you cannot inspect without
building a compiler is a Bible with an unnecessary gate in front of it.

Browse or audit the source directly:

- `src/data/mod.rs` — index of all 55 embedded editions
- `src/data/<module>.rs` — generated Rust data for one translation (for example `en_kjv.rs`, `zh_cuv_s.rs`, `ar_vandyck.rs`)
- `tools/generated_manifest.json` — per-translation counts, first/last references, and SHA-256 hashes
- `NOTICE.md` — per-translation source, copyright, license, and attribution details
- `LICENSES/` — full third-party license texts

Static verification needs only Python 3.10+. No Cargo, no nightly toolchain, no
twenty-minute first build:

```bash
python tools/verify_generated.py
```

`verify_generated.py` checks every generated module against
`tools/translation_specs.py` and the manifest, including book order, testament,
chapter/verse ordering, metadata, hashes, totals, and per-file size. It does not
require Cargo. It is, in the most literal sense, the part of the project that
checks whether the generated Bible is still the Bible.

The project is distributed as GitHub source, not as a crates.io package. Embedded
scripture data is under `src/data/`; `Cargo.toml` sets `publish = false` to keep
the ~443 MB source tree out of the crate registry. Yes, a crate that contains
several complete Bibles is not a crate in the crates.io sense. We checked.

## Build and run

Requirements: Rust **1.70 or newer**. There are no third-party crates, no build
scripts, no proc macros, and no `unsafe`. The dependency graph is a straight
line with one node on it.

```bash
cargo build --release
cargo test
cargo run --release -- languages
```

The Cargo package is `rust-rewrite-bible`; the library is `bible_rs`; the command-line binary is `rust-bible`.
The first build is slow because the compiler has to read 443 MB of source. The
second build is fast because the compiler would rather not do that again.

### CLI commands

| Command | Purpose |
| --- | --- |
| `list` | List translations with ID, language code, coverage, license, and title |
| `languages` | List the 41 language labels and their translation IDs |
| `books <translation>` | List books grouped by Old and New Testament |
| `read <translation> <reference>` | Read a chapter or verse range |
| `search <query>` | Search selected translations with optional filters |
| `compare <reference>` | Compare one verse across selected translations |
| `info <translation>` | Show source, copyright, license, and edition metadata |
| `stats [translation]` | Show books, chapters, verses, characters, and byte counts |
| `help`, `version` | Show help or version information |

Common options:

- `--translation <spec>` / `--translations <spec>` — selectors accept stable IDs, source IDs, abbreviations, titles, or unambiguous language labels; repeat the flag or use commas
- `--language <lang>` / `--lang <lang>` — select a language label or language code; repeatable or comma-separated
- `--coverage full|ot|nt` — filter by full Bible, Old Testament, or New Testament
- `--testament old|new` — restrict `search` to one testament
- `--case-sensitive` — make `search` case-sensitive
- `--limit <n>` — search result limit (default `50`)
- `--` — terminate option parsing; everything after it is literal text

Exit codes: `0` success, `2` usage/unknown translation/unknown reference, `1` registry validation or internal error.

### CLI examples

```bash
cargo run --release -- list --coverage full
cargo run --release -- languages
cargo run --release -- books zh-cuv-s
cargo run --release -- read en-kjv "John 3:16"
cargo run --release -- read zh-cuv-s 创世记 1
cargo run --release -- read en-kjv John 3:16-18
cargo run --release -- search "in the beginning" --language en --limit 20
cargo run --release -- compare "John 3:16" --translation en-kjv,zh-cuv-s
cargo run --release -- info en-kjv
cargo run --release -- stats en-kjv
```

References accept:

- English names and abbreviations: `John 3:16`, `1 Cor 13:4-7`, `Ps 23`
- Simplified and Traditional Chinese names: `约 3:16`, `創世記 1`
- Numeric canonical book order: `43 3:16` (John is book 43)
- Chapter-only, single-verse, and verse-range forms
- Full-width digits, colons, and hyphens such as `约３：１６`
- Localized book names present in a translation for `read`

That last one is the interesting part: the parser has to survive "John 3:16",
"約翰福音 3:16", "約３：１６", and a user who types a book name that only exists
in one of the 55 editions. The alternative was making every user learn canonical
book IDs. The parser was cheaper.

## Library API

The API is intentionally boring. A Bible library should be the least surprising
part of your dependency tree, and `bible_rs` is aiming for "works on the first
try" rather than "interesting error messages."

```rust
use bible_rs::{
    compare_verse, parse_reference, read_verse_range, resolve_translation, search, SearchOptions,
};

fn main() {
    let reference = parse_reference("John 3:16", None).expect("valid reference");
    let verses = read_verse_range("en-kjv", &reference).expect("verse exists");
    println!("{}", verses[0].text);

    let filters: &[&str] = &["en-kjv", "zh-cuv-s"];
    let comparison = compare_verse(&reference, Some(filters)).expect("verse exists");
    for item in comparison.references {
        println!("{}: {}", item.translation.id, item.text);
    }

    let translations = vec![resolve_translation("en-kjv").expect("known translation")];
    let options = SearchOptions::new("beginning")
        .with_translations(translations)
        .limit(10);
    let result = search(&options).expect("valid query");
    println!("{} match(es)", result.total_matches);
}
```

Core library areas:

- **Registry and metadata:** `translations()`, `resolve_translation()`, `select_translations()`, `list_languages()`, `translations_for_languages()`, `validate()`
- **References:** `parse_reference()`, `parse_reference_for_translation()`, `canonical_book()`, `CANONICAL_BOOKS`
- **Reading and comparison:** `read_chapter()`, `read_verse_range()`, `compare_verse()`, `statistics()`
- **Search:** `search()`, `SearchOptions`, `SearchOptions::new().with_translations(...).limit(...)`, case sensitivity, testament filter
- **Data model:** `Translation`, `Book`, `Chapter`, `Verse`, `Coverage`, `Testament`, `LicenseKind`, `TranslationStats`
- **Errors:** `LookupError`, `ReferenceError`, `BibleError`, `SearchError`

All embedded data is `'static`, so returned references borrow the compiled-in
corpus without allocation except for owned metadata strings such as summaries
and matched display text. If you were hoping for an ORM, a plugin system, or an
async database pool, this is the wrong library, and that is the point.

### Search behavior

- Simple substring search, not fuzzy matching or stemming
- Case-insensitive by default using Unicode lowercase folding
- Reports both the character index in the original verse and the original-case matched substring
- `SearchOptions::new(...)` defaults to a limit of 50; use `.limit(usize::MAX)` for no limit in the library or `--limit` in the CLI
- Empty queries and a zero limit return `SearchError`
- An empty translation list in the library API searches all translations, so `SearchError::NoTranslations` is only reachable when the registry itself contains no translations

The search engine is a substring scan. It is not semantic, not vector-based, not
powered by a model, and not going to hallucinate a verse. It will find `God` in
the KJV and `神` in the CUV, which is the level of theological insight the README
is prepared to promise.

## Data fidelity and scope

The embedded text is generated from eBible.org Verse-Per-Line (VPL) archives.
The generator is deterministic, which matters because "trust me, the text is
unchanged" is not a verification strategy.

- Verse wording, punctuation, bracketed supplied words such as `[be]`, and paragraph markers such as `¶` are preserved
- The leading `BOOK C:V` reference prefix is converted into structured Rust fields rather than repeated inside every string
- Unicode bidirectional controls used only to render the reference prefix are removed; no visible character is changed
- Explicit empty verse-number slots present in a source edition (for example Luke 17:36 in `en-web`) are preserved as empty strings rather than filled with invented text
- Localized book titles come from the same edition's USFM metadata (`\toc1`, then `\toc2`, `\mt1`, `\h`)
- No translation is reworded, corrected, or normalized

The last bullet is the whole editorial policy: we do not fix the Bible. If a
source edition has an empty verse slot, the empty verse slot stays. If a source
uses `[be]`, the brackets stay. A rewrite in Rust is not permission to rewrite
the text.

This project embeds the **66-book Protestant canon**. Some eBible packages
additionally contain deuterocanonical books; those books are excluded as a scope
decision, not edited. The collection includes one Old Testament-only edition
(`he-masoretic`) and two New Testament-only editions (`el-byzantine`, `el-sbl`).
Canon is a centuries-old argument; this repository is not reopening it in a pull
request.

## Translation catalog

### Languages (41 labels)

| Language | Code(s) | Translations | Stable IDs |
| --- | --- | ---: | --- |
| Arabic | `ar` | 2 | `ar-vandyck`, `ar-nav` |
| Assamese | `as` | 1 | `as-irv` |
| Bengali | `bn` | 1 | `bn-irv` |
| Burmese | `my` | 1 | `my-judson` |
| Chinese (Simplified) | `zh-Hans` | 2 | `zh-cuv-s`, `zh-ccb` |
| Chinese (Traditional) | `zh-Hant` | 1 | `zh-cuv-t` |
| Czech | `cs` | 1 | `cs-kralicka1613` |
| Dutch | `nl` | 1 | `nl-1917` |
| English | `en` | 3 | `en-kjv`, `en-web`, `en-bsb` |
| French | `fr` | 2 | `fr-lsg`, `fr-sbl` |
| German | `de` | 1 | `de-luther1912` |
| Greek (Koine) | `grc` | 2 | `el-byzantine`, `el-sbl` |
| Gujarati | `gu` | 1 | `gu-irv` |
| Hausa | `ha` | 1 | `ha-ocb` |
| Hebrew (Biblical) | `hbo` | 1 | `he-masoretic` |
| Hebrew (Modern) | `he` | 1 | `he-modern` |
| Hindi | `hi` | 1 | `hi-irv` |
| Igbo | `ig` | 1 | `ig-ocb` |
| Italian | `it` | 2 | `it-diodati1885`, `it-freedom` |
| Japanese | `ja` | 1 | `ja-freedom` |
| Kannada | `kn` | 1 | `kn-irv` |
| Malayalam | `ml` | 1 | `ml-irv` |
| Marathi | `mr` | 1 | `mr-irv` |
| Nepali | `ne` | 1 | `ne-ulb` |
| Odia | `or` | 1 | `or-irv` |
| Persian | `fa` | 1 | `fa-opv` |
| Portuguese (Brazil) | `pt-BR` | 2 | `pt-bpm`, `pt-bl` |
| Punjabi | `pa` | 1 | `pa-irv` |
| Romanian (Cyrillic) | `ro-Cyrl` | 1 | `ro-cornilescu` |
| Russian | `ru` | 2 | `ru-synodal`, `ru-freedom` |
| Serbian (Latin) | `sr-Latn` | 2 | `sr-dk`, `sr-nsp` |
| Spanish | `es` | 3 | `es-rv1909`, `es-bll`, `es-nbv` |
| Swahili | `sw` | 2 | `sw-onmm`, `sw-ulb` |
| Tagalog | `tl` | 1 | `tl-ulb` |
| Tamil | `ta` | 1 | `ta-irv` |
| Telugu | `te` | 1 | `te-irv` |
| Thai | `th` | 1 | `th-freedom` |
| Ukrainian | `uk` | 2 | `uk-kulish`, `uk-freedom` |
| Urdu | `ur` | 1 | `ur-ucv` |
| Vietnamese | `vi` | 1 | `vi-1934` |
| Yoruba | `yo` | 1 | `yo-ocb` |

<details>
<summary><strong>All 55 translations (stable ID, edition, coverage, license)</strong></summary>

| Stable ID | Language | Edition | Coverage | License |
| --- | --- | --- | --- | --- |
| `zh-cuv-s` | Chinese (Simplified) | Chinese Union Version (Simplified) | Full Bible (66) | Public Domain |
| `zh-cuv-t` | Chinese (Traditional) | Chinese Union Version (Traditional) | Full Bible (66) | Public Domain |
| `zh-ccb` | Chinese (Simplified) | Biblica® Open Chinese Contemporary Bible | Full Bible (66) | CC BY-SA 4.0 |
| `en-kjv` | English | King James Version (1769) | Full Bible (66) | Public Domain |
| `en-web` | English | World English Bible | Full Bible (66) | Public Domain |
| `en-bsb` | English | Berean Standard Bible | Full Bible (66) | Public Domain |
| `es-rv1909` | Spanish | Reina-Valera 1909 | Full Bible (66) | Public Domain |
| `fr-lsg` | French | Louis Segond 1910 | Full Bible (66) | Public Domain |
| `de-luther1912` | German | Luther Bible 1912 | Full Bible (66) | Public Domain |
| `pt-bpm` | Portuguese (Brazil) | Bíblia Portuguesa Mundial | Full Bible (66) | Public Domain |
| `ru-synodal` | Russian | Russian Synodal Translation | Full Bible (66) | Public Domain |
| `ar-vandyck` | Arabic | Arabic Van Dyck Bible | Full Bible (66) | Public Domain |
| `ar-nav` | Arabic | Biblica® Open New Arabic Version | Full Bible (66) | CC BY-SA 4.0 |
| `it-diodati1885` | Italian | Diodati Bible 1885 | Full Bible (66) | Public Domain |
| `nl-1917` | Dutch | Dutch Bible 1917 | Full Bible (66) | Public Domain |
| `cs-kralicka1613` | Czech | Bible Kralická 1613 | Full Bible (66) | Public Domain |
| `ja-freedom` | Japanese | Japanese Freedom Bible | Full Bible (66) | Public Domain |
| `fa-opv` | Persian | Old Persian Version | Full Bible (66) | Public Domain |
| `sr-dk` | Serbian (Latin) | Serbian Daničić–Karadžić Bible | Full Bible (66) | Public Domain |
| `uk-kulish` | Ukrainian | Ukrainian Kulish–Puluy Bible | Full Bible (66) | Public Domain |
| `vi-1934` | Vietnamese | Vietnamese Bible (Cadman) | Full Bible (66) | Public Domain |
| `ro-cornilescu` | Romanian (Cyrillic) | Romanian Cornilescu Bible 1924 (Cyrillic) | Full Bible (66) | Public Domain |
| `th-freedom` | Thai | Thai Freedom Bible | Full Bible (66) | Public Domain |
| `my-judson` | Burmese | Burmese Judson Bible 1840 | Full Bible (66) | Public Domain |
| `hi-irv` | Hindi | Indian Revised Version (Hindi) | Full Bible (66) | CC BY-SA 4.0 |
| `bn-irv` | Bengali | Indian Revised Version (Bengali) | Full Bible (66) | CC BY-SA 4.0 |
| `ta-irv` | Tamil | Indian Revised Version (Tamil) | Full Bible (66) | CC BY-SA 4.0 |
| `te-irv` | Telugu | Indian Revised Version (Telugu) | Full Bible (66) | CC BY-SA 4.0 |
| `ur-ucv` | Urdu | Biblica® Open Urdu Contemporary Version | Full Bible (66) | CC BY-SA 4.0 |
| `tl-ulb` | Tagalog | Tagalog Unlocked Literal Bible | Full Bible (66) | CC BY-SA 4.0 |
| `sw-onmm` | Swahili | Biblica® Open Swahili Neno: Maandiko Matakatifu | Full Bible (66) | CC BY-SA 4.0 |
| `ne-ulb` | Nepali | Nepali Unlocked Literal Bible | Full Bible (66) | CC BY-SA 4.0 |
| `as-irv` | Assamese | Indian Revised Version (Assamese) | Full Bible (66) | CC BY-SA 4.0 |
| `gu-irv` | Gujarati | Indian Revised Version (Gujarati) | Full Bible (66) | CC BY-SA 4.0 |
| `ig-ocb` | Igbo | Biblica® Open Igbo Contemporary Bible | Full Bible (66) | CC BY-SA 4.0 |
| `kn-irv` | Kannada | Indian Revised Version (Kannada) | Full Bible (66) | CC BY-SA 4.0 |
| `ml-irv` | Malayalam | Indian Revised Version (Malayalam) | Full Bible (66) | CC BY-SA 4.0 |
| `mr-irv` | Marathi | Indian Revised Version (Marathi) | Full Bible (66) | CC BY-SA 4.0 |
| `or-irv` | Odia | Indian Revised Version (Odia) | Full Bible (66) | CC BY-SA 4.0 |
| `pa-irv` | Punjabi | Indian Revised Version (Punjabi) | Full Bible (66) | CC BY-SA 4.0 |
| `yo-ocb` | Yoruba | Biblica® Open Yoruba Contemporary Bible | Full Bible (66) | CC BY-SA 4.0 |
| `pt-bl` | Portuguese (Brazil) | Bíblia Livre (Brazilian Portuguese) | Full Bible (66) | CC BY 3.0 Brazil |
| `ru-freedom` | Russian | Russian Freedom Bible | Full Bible (66) | Public Domain |
| `es-bll` | Spanish | Biblia Libre Latinoamericana | Full Bible (66) | Public Domain |
| `fr-sbl` | French | Sainte Bible Libre pour le monde | Full Bible (66) | Public Domain |
| `it-freedom` | Italian | Bibbia della libertà italiana | Full Bible (66) | Public Domain |
| `uk-freedom` | Ukrainian | Ukrainian Freedom Bible | Full Bible (66) | Public Domain |
| `sw-ulb` | Swahili | Swahili Unlocked Literal Bible | Full Bible (66) | CC BY-SA 4.0 |
| `es-nbv` | Spanish | Biblica® Open Nueva Biblia Viva | Full Bible (66) | CC BY-SA 4.0 |
| `sr-nsp` | Serbian (Latin) | Biblica® Novi srpski prevod (Latin) | Full Bible (66) | CC BY-SA 4.0 |
| `ha-ocb` | Hausa | Biblica® Open Hausa Contemporary Bible | Full Bible (66) | CC BY-SA 4.0 |
| `he-modern` | Hebrew (Modern) | Modern Hebrew Bible (Delitzsch) | Full Bible (66) | Public Domain |
| `he-masoretic` | Hebrew (Biblical) | Masoretic Text (Ancient Hebrew) | Old Testament (39) | Public Domain |
| `el-byzantine` | Greek (Koine) | Byzantine Greek New Testament (1904) | New Testament (27) | Public Domain |
| `el-sbl` | Greek (Koine) | SBL Greek New Testament | New Testament (27) | CC BY 4.0 |

</details>

Module names replace `-` with `_`: for example `zh-cuv-s` is in `src/data/zh_cuv_s.rs`.

## Licensing and attribution

The **MITNC-1.0 license** in `LICENSE` applies only to the Rust program code,
build/verification tooling, and original project documentation. It does **not**
apply to the Bible texts. This is the part where "just slap MIT on it" stops
being a valid strategy.

MITNC-1.0 is MIT plus a "No Claude" exclusion, published at
<https://github.com/the-shop/mitnc>: it grants no rights to Anthropic,
PBC, its affiliates, or automated systems acting for them, including training,
evaluation, and crawling. It is source-available, not OSI-approved open source,
because it discriminates against a class of recipients. We are telling you that
up front instead of burying it in a footnote.

`LICENSE` is the upstream text with only the copyright line changed, exactly as
the upstream instructions require; `LICENSES/MITNC-1.0.txt` is the unmodified
upstream copy. `Cargo.toml` uses `license-file = "LICENSE"` as recommended
upstream.

Each Bible text keeps its own license:

- **30 Public Domain** editions
- **23 CC BY-SA 4.0** editions
- **1 CC BY 4.0** edition (`el-sbl`)
- **1 CC BY 3.0 Brazil** edition (`pt-bl`)

See [`NOTICE.md`](NOTICE.md) for per-translation source packages, copyright notices, attribution, trademark notes, and license details, and [`LICENSES/`](LICENSES) for the full legal texts:

- `LICENSES/MITNC-1.0.txt`
- `LICENSES/CC-BY-SA-4.0.txt`
- `LICENSES/CC-BY-4.0.txt`
- `LICENSES/CC-BY-3.0-BR.txt`

Repository-wide SPDX summary (Cargo metadata intentionally uses `license-file = "LICENSE"`, as upstream recommends for this custom license):

`LicenseRef-MITNC-1.0 AND CC-BY-SA-4.0 AND CC-BY-4.0 AND LicenseRef-CC-BY-3.0-BR`

`LicenseRef-CC-BY-3.0-BR` denotes the Creative Commons Attribution 3.0 Brazil port used by `pt-bl`; its legal code is included in `LICENSES/CC-BY-3.0-BR.txt`.

Important redistribution notes:

- Creative Commons texts require attribution and, where applicable, ShareAlike compliance when modified or adapted.
- Biblica® editions retain their trademark and unmodified-work requirements; see the Biblica notice in `NOTICE.md`.
- The KJV has a Crown patent/printing-rights note for the United Kingdom.
- The "World English Bible" name is a trademark of eBible.org; modified texts may not use that name.
- This is not legal advice. Verify obligations with the full license texts for any redistribution or derivative work.

If you fork this to build a Bible app, the code is easy; the licensing is the
part that will keep you up at night. Read `NOTICE.md` before shipping. The
trademark clauses are not decorative.

## Regenerating the embedded source

Generated modules in `src/data/` are deterministic and committed as source. Do
not edit them by hand; update `tools/translation_specs.py` and regenerate. A
hand-edited generated file is just a future merge conflict with a religious
theme.

Raw eBible packages are not committed because they are large and unnecessary for reading the source. A full regeneration uses:

1. VPL archives in `source-data/ebible_zips/<ebible_id>_vpl.zip` for the editions listed in `tools/translation_specs.py`.
2. USFM archives in `source-data/usfm_zips/<stable-id>.zip` for localized book titles (`python tools/extract_book_names.py --write-config` writes the URL list).
3. Fallback data in `source-data/book_names.json` when a USFM title is unavailable.
4. Run `python tools/fetch_sources.py` to download any missing VPL archives; `tools/verify_generated.py` verifies the resulting generated text against the manifest's SHA-256 hashes.
5. Run `python tools/extract_book_names.py --extract`.
6. Run `python tools/generate_rust.py` (all editions) or `--translations id1,id2` (subset). Full runs update `src/data/mod.rs` and `tools/generated_manifest.json`.
7. Run `python tools/build_notice.py` and `python tools/verify_generated.py`.
8. When a Rust toolchain is available, run `cargo test`.

`tools/generated_manifest.json` records counts, SHA-256 hashes of every verse sequence, first/last references, and totals. `tools/verify_generated.py` performs static validation without compiling Rust.

The toolchain is Python plus a zip file. It is not glamorous. It is reproducible.
Those are different qualities, and this project chose the second one.

## Repository layout

```text
src/
  lib.rs               public library API and reading/comparison helpers
  model.rs             static data model and statistics
  reference.rs         canonical books, aliases, and reference parsing
  registry.rs          translation lookup, filters, language summaries, validation
  search.rs            Unicode-aware substring search
  main.rs              rust-bible CLI
  data/
    mod.rs             all 55 data modules
    *.rs               generated scripture data
tests/
  integration.rs       library integration tests
tools/
  translation_specs.py curated metadata for every translation
  fetch_sources.py      VPL archive downloader
  generate_rust.py     deterministic VPL-to-Rust generator
  extract_book_names.py USFM book-name extraction
  build_notice.py      generates NOTICE.md from the same metadata
  verify_generated.py  static data verification
  validate_ebible.py   diagnostic report for downloaded VPL archives
  generated_manifest.json
LICENSES/              third-party license texts
NOTICE.md              attribution and license details
```

## Contributing, security, and conduct

- [`CONTRIBUTING.md`](CONTRIBUTING.md) / [`CONTRIBUTING.zh-CN.md`](CONTRIBUTING.zh-CN.md) / [`CONTRIBUTING.zh-TW.md`](CONTRIBUTING.zh-TW.md)
- [`SECURITY.md`](SECURITY.md)
- [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md)

Please open an issue before proposing large structural changes or adding a new translation so licensing and source verification can be reviewed first.

Adding a translation is not a matter of pasting text into a new module. It needs
a source package, a license, attribution, and a generated hash. "It was on a
website" is not a provenance chain.

## FAQ

**Does this need to be compiled to read the Bible data?**  
No. The text is ordinary Rust source under `src/data/`, and the static verification tools run without Rust.

**Is this a Bible translation into the Rust programming language?**  
No. Rust is the storage and query implementation language; the scripture remains in 41 human-language labels.

**So why rewrite it in Rust at all?**  
Because the internet demanded a Rust rewrite, and this was the least harmful
one available. The text is unchanged; only the access layer is new.

**Does it include the Old and New Testaments?**  
Yes. 52 editions contain both testaments (66 books each), plus one Masoretic Hebrew Old Testament and two Greek New Testaments.

**Why are some verse entries empty?**  
A few source VPL files contain explicitly numbered empty verse slots for verses omitted by that edition. They are preserved verbatim rather than filled with invented text.

**Does this include the deuterocanonical books?**  
No. This repository deliberately embeds the 66-book Protestant canon. Some source packages contain additional books, which are excluded by scope.

**Is this production-ready?**  
The data is checked, the code has no third-party dependencies, and the build is
plain `cargo`. Whether that counts as production-ready depends on your definition
of production. It is certainly README-ready.
