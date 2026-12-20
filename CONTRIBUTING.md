# Contributing to rust-rewrite-bible

Thank you for helping improve **rust-rewrite-bible** (Rust 重写圣经), a dependency-free Rust library (`bible_rs`) and command-line reader (`rust-bible`) that embeds **55 Bible translations** across **41 language labels** as static Rust source data. The collection currently includes 30 Public Domain translations, 23 CC BY-SA 4.0 translations, 1 CC BY 4.0 translation, and 1 CC BY 3.0 Brazil translation: 52 full 66-book Bibles, 1 Old Testament, and 2 New Testaments.

Contributions are welcome: bug reports, parser/reference/search/CLI fixes, tooling improvements, documentation, verified metadata corrections, and well-licensed new translations. By participating, you agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md). For security vulnerabilities, do not open a public issue; follow [SECURITY.md](SECURITY.md).

## Project layout and source-only status

- `src/lib.rs`, `src/model.rs`, `src/reference.rs`, `src/registry.rs`, `src/search.rs`, and `src/main.rs` — hand-written Rust library, reference parser, search, registry, and CLI.
- `src/data/*.rs` and `src/data/mod.rs` — generated Rust modules containing the embedded translations and their metadata. Do not edit these files by hand.
- `tools/translation_specs.py` — curated metadata for every translation (stable ID, eBible source ID, language, titles, license, copyright, coverage, and notes).
- `tools/generate_rust.py` — builds `src/data/*.rs`, `src/data/mod.rs`, and `tools/generated_manifest.json` from eBible Verse Per Line (VPL) archives.
- `tools/extract_book_names.py` — extracts localized book titles from eBible USFM archives.
- `tools/build_notice.py` — regenerates [NOTICE.md](NOTICE.md) from `tools/translation_specs.py` and the generated manifest.
- `tools/verify_generated.py` — static, Python-only verification of the generated data and manifest; it does not need a Rust toolchain.
- `tools/validate_ebible.py` — diagnostic report for downloaded eBible VPL archives.
- `tests/integration.rs` — Rust integration tests for the library.
- `LICENSE`, `LICENSES/`, and `NOTICE.md` — licensing, attribution, and per-translation notices.

**Source-only output.** The repository is maintained as source-only output. The project owner does not require compiled artifacts, and build output such as `target/` is gitignored. Do not assume compiled binaries or other build artifacts are committed. Downloaded archives and working files under `source-data/`, Python caches, Python bytecode, and OS metadata files are also ignored by git (see `.gitignore`); do not commit them. By contrast, `tools/generated_manifest.json` (the per-translation counts, SHA-256 digests, and totals) is part of the tracked generated output and should be regenerated and committed whenever the data changes; do not hand-edit it.

**Toolchain note.** The environment currently used to maintain this repository has **no Rust toolchain installed**, and the embedded data is produced directly as Rust source files. Python 3.10 or newer (standard library only) is sufficient for the generation and verification workflow. If you have a Rust toolchain, run the Rust checks described below; never report tests, formatting, or builds as passing unless you actually ran them.

## Licensing boundaries

- The MITNC-1.0 license in [LICENSE](LICENSE) applies **only** to the Rust program code, the build and verification tooling, and the original project documentation. By submitting a contribution to those parts, you agree to license it under MITNC-1.0 unless you explicitly state otherwise. MITNC-1.0 is MIT plus a "No Claude" exclusion: it grants no rights to Anthropic, PBC, its affiliates, or automated systems acting for them. It is **source-available, not OSI-approved open source**, because it discriminates against a class of recipients.
- The MITNC-1.0 license does **not** apply to any Bible text. Every embedded translation keeps its own license, recorded in its metadata in `src/data/`, in [NOTICE.md](NOTICE.md), and in the full license texts under [LICENSES/](LICENSES/):
  - Public Domain: 30 translations
  - CC BY-SA 4.0: 23 translations
  - CC BY 4.0: 1 translation
  - CC BY 3.0 Brazil: 1 translation
- Public Domain texts are not protected by copyright. Creative Commons texts remain under their original licenses. Some translations carry additional trademark or regional notices, including Biblica trademark and unmodified-work requirements, the World English Bible trademark, and the United Kingdom Crown patent note for the King James Version. Respect the `copyright`, `license_note`, and `NOTICE.md` terms for every translation.
- Never add Bible text from an all-rights-reserved translation or one under incompatible or unclear terms, and never import wording from another translation to "fix" an embedded one. Do not strip or alter copyright, attribution, license, or trademark notices.
- Embedded texts come from eBible.org VPL archives. Verse wording, punctuation, bracketed supplied words such as `[be]`, and paragraph markers such as `¶` are preserved verbatim. The only structural changes are:
  1. the `BOOK C:V` reference prefix is converted into structured Rust data instead of being repeated in every string;
  2. Unicode bidirectional control characters used only to render the reference prefix are removed, with no visible character changes;
  3. empty verse-number slots present in the source (verses a translation omits, such as Luke 17:36 in `en-web`) are preserved as empty strings rather than filled with invented text;
  4. localized book titles come from the same translation's USFM metadata (`\toc1`, then `\toc2`, `\mt1`, `\h`).

No translation is reworded, corrected, or normalized.

## Reporting issues

Search existing issues first, then open an issue on the repository's GitHub issue tracker. For large structural changes, open an issue to discuss the design before writing code. Include:

- what you expected and what actually happened;
- the affected stable translation ID(s) (for example `en-kjv` or `zh-cuv-s`), the command or library call, and a specific `Book chapter:verse` reference when applicable;
- your platform and, for build or runtime problems, the Rust version from `rustc --version`;
- the smallest reproduction you can manage. Do not paste entire chapters or large copyrighted passages; quote only what is needed to identify the problem.

Use issues for bugs, documentation gaps, tooling problems, and metadata questions. Report security vulnerabilities privately through [SECURITY.md](SECURITY.md), not in a public issue. Rights holders with attribution or takedown requests should contact the maintainers privately through the repository's GitHub channels rather than posting a public issue.

## Proposing text or metadata corrections

Distinguish between problems in our conversion and the upstream text itself:

- **Conversion or generator bugs.** If our output does not faithfully reflect the upstream eBible VPL archive (missing or extra verse slots, broken Unicode, wrong book order or localized book name, mismatched counts, wrong stable ID, or metadata that disagrees with `tools/translation_specs.py`), open an issue or pull request. Cite the upstream archive (`https://ebible.org/Scriptures/<ebible_id>_vpl.zip` or its `_about.htm`), the affected stable ID, and the exact reference. Fix the generator or specs and regenerate; never patch `src/data/*.rs` by hand.
- **Upstream wording, punctuation, or versification.** Embedded text is preserved verbatim from eBible.org and is not ours to rewrite. If the upstream text appears wrong, report it to eBible.org or the original rights holder. If a corrected upstream release is published, propose a regeneration from the updated archive. Any change that is not verbatim from the upstream source requires maintainer and license review; for CC BY-SA 4.0 texts, changes must comply with attribution and ShareAlike terms, and Biblica texts must be handled according to the trademark and unmodified-work requirements in [NOTICE.md](NOTICE.md).
- **Metadata or attribution corrections.** Propose changes in `tools/translation_specs.py` (and `ATTRIBUTIONS` in `tools/build_notice.py` when the NOTICE attribution needs to change) with verifiable evidence: the archive's `_about.htm`, eBible.org's catalog page, or the publisher's licensing page. Include the exact source URL and the quoted license or copyright line, then regenerate the data and [NOTICE.md](NOTICE.md) instead of editing generated files.
- **Do not copy from other translations.** A correction must come from the same translation's upstream source or its rights holder. Reproducing a copyrighted translation in an issue or pull request is not acceptable beyond the short excerpt needed to document the problem.

## Adding a new translation

New translations are accepted only when the source and license can be verified and the maintainers have vetted the license. Open a proposal issue before investing in a large pull request so maintainers can confirm eligibility and avoid duplicate editions.

### Source requirements

- A public eBible.org Verse Per Line archive at `https://ebible.org/Scriptures/<ebible_id>_vpl.zip`. The `ebible_id` is recorded in `tools/translation_specs.py` and embedded as `source_id` and `source_url`.
- The VPL ZIP must contain exactly one `*_vpl.txt` file. Every non-empty line for the declared coverage must be a parseable VPL reference plus text. Unknown book codes, duplicate verses, empty chapters, missing books, unsupported control characters (`\x00`, `\r`, `\n`), unparsed lines, or chapter/verse numbers outside 1–65535 cause generation to fail.
- Coverage must match the content and the project's canon scope:
  - `FullBible`: 66 books (39 Old Testament and 27 New Testament), 1,189 chapters;
  - `OldTestament`: 39 books, 929 chapters;
  - `NewTestament`: 27 books, 260 chapters.
- Source packages that include deuterocanonical books are still embedded as the 66-book Protestant canon only; that is a project scope decision, not a modification of the text. Do not silently add or drop books outside the declared coverage.
- Localized book names are extracted from a USFM archive at `https://ebible.org/Scriptures/<ebible_id>_usfm.zip`, stored locally as `source-data/usfm_zips/<project_id>.zip` (where `project_id` is the stable ID). If no USFM archive is available, a verified fallback mapping may be added in `tools/extract_book_names.py`, but every expected book must resolve to that edition's own localized name.

### Vetted license acceptance

Every translation must pass license vetting by the maintainers before it is embedded. The currently accepted `LicenseKind` values are limited to:

| `LicenseKind` | Accepted license |
| --- | --- |
| `PublicDomain` | Public Domain, or a CC0 / public-domain dedication |
| `CcBy4_0` | CC BY 4.0 |
| `CcBy3_0` | CC BY 3.0 Brazil |
| `CcBySa4_0` | CC BY-SA 4.0 |

Translations under any other terms (including NonCommercial, NoDerivatives, all rights reserved, or unclear or conflicting licenses) are not accepted. Do not add a new `LicenseKind` variant without prior maintainer approval: it requires legal review and coordinated updates to `src/model.rs`, `LICENSE_NOTES`, `LICENSE_LABELS`, `LICENSES/`, `NOTICE.md`, and the verification counts.

Your proposal and pull request must include verifiable license evidence:

- a link to the eBible.org package or its `_about.htm`, plus the publisher's license statement;
- the exact copyright or attribution line to embed in `copyright` and list in `NOTICE.md`;
- confirmation that redistribution in source form is permitted, and whether modification is allowed (this project embeds texts unmodified);
- any trademark, ShareAlike, attribution, or regional restrictions that must be reflected in `note`, `license_note`, `ATTRIBUTIONS`, or `NOTICE.md`.

For CC BY-SA 4.0 texts and Biblica-sourced works, retain the required trademark notice and unmodified-work statements in [NOTICE.md](NOTICE.md). For CC BY texts, provide proper attribution and a link to the license. When in doubt, ask in the proposal issue before opening a pull request.

### Stable ID and metadata rules

Every translation needs a unique, permanent stable ID. IDs appear in the CLI, library lookups, generated filenames and module names, `NOTICE.md`, and downstream user scripts, so **never rename or reuse an ID** once it has been published.

- Use lowercase ASCII letters, digits, and hyphens in the form `[a-z0-9]+(-[a-z0-9]+)+`.
- Start with the primary language subtag that matches `language_code` (for example `en-kjv`, `zh-cuv-s`, `pt-bl`, `sr-nsp`, `he-masoretic`, or `el-sbl`). Add a short, edition-specific suffix; use extra segments only when needed to distinguish script or edition (`zh-cuv-s` versus `zh-cuv-t`).
- Do not use underscores, spaces, uppercase letters, or a leading digit in the ID. The Rust module name is derived as `id.replace("-", "_")` (for example `en-kjv` becomes `src/data/en_kjv.rs`), so the replaced ID must be a valid module identifier.
- The ID must not duplicate any existing `id`, derived `module`, or `ebible_id` (`source_id`) in `tools/translation_specs.py`.
- Fill in every `spec(...)` field accurately and non-emptily:
  - `id`, `ebible_id` (matching the eBible.org archive name), and the automatically derived `module`;
  - `language_code` (a BCP 47-style tag such as `en`, `zh-Hans`, `pt-BR`, `sr-Latn`, or `grc`), the native `language_name`, and the English `language_name_en`;
  - the native `title`, English `title_en`, `abbreviation`, and `year` (use the source edition year, or `draft` only when the source itself is a draft);
  - `license` (one of the vetted values above), `copyright` (the exact attribution line), optional `note`, and `coverage` (`FullBible`, `OldTestament`, or `NewTestament`).
- To group a new edition under an existing language label, reuse that label's exact `language_code` and `language_name_en`; `list_languages` groups by both fields. A new language label needs an accurate native name and English name.

### Steps to add a translation

1. **Propose** the translation in an issue with the eBible ID, coverage, license evidence, attribution, and proposed stable ID.
2. **Add the spec** to `TRANSLATIONS` in `tools/translation_specs.py` using the `spec(...)` helper. If the translation needs a specific attribution, add it to `ATTRIBUTIONS` in `tools/build_notice.py`.
3. **Register book-name extraction** in the `TRANSLATIONS` list in `tools/extract_book_names.py` (the tuple of `ebible_id`, `project_id`, and expected coverage), and place the USFM archive locally or add verified fallback names.
4. **Download the source archives** into the gitignored `source-data/` directory:
   - `source-data/ebible_zips/<ebible_id>_vpl.zip`
   - `source-data/usfm_zips/<project_id>.zip` (for localized book names)
   `source-data/book_names.json` is the local fallback catalog read by `tools/extract_book_names.py`.
5. **Generate locally** from the repository root:

   ```sh
   python tools/extract_book_names.py
   python tools/generate_rust.py
   python tools/build_notice.py
   python tools/verify_generated.py
   ```

   A full `generate_rust.py` run writes `src/data/*.rs`, `src/data/mod.rs`, and `tools/generated_manifest.json`; all three are checked-in generated outputs and should be committed when they change. `build_notice.py` consumes the manifest and rewrites `NOTICE.md`. For quick iteration on selected modules, `python tools/generate_rust.py --translations <id>[,<id>...]` regenerates only those modules and does not update `src/data/mod.rs` or the manifest; a full run also accepts `--no-mod` to skip rewriting them. Finish with a full run.
6. **Update count guards intentionally.** The repository currently asserts 55 translations, 41 language labels, the coverage split (52 full / 1 Old Testament / 2 New Testament), and the license distribution (30 Public Domain / 23 CC BY-SA 4.0 / 1 CC BY 4.0 / 1 CC BY 3.0 Brazil) in `tools/verify_generated.py`, `tools/build_notice.py`, and `tests/integration.rs`. Adding a translation requires updating those totals consistently along with any documentation summaries; do not weaken the checks.
7. **Commit only intended source changes:** the updated `tools/` sources, the new generated `src/data/<module>.rs`, updated `src/data/mod.rs`, regenerated `tools/generated_manifest.json` and `NOTICE.md`, the count updates, and tests or documentation. Do not commit `source-data/`, `target/`, `tools/__pycache__/`, Python bytecode, or OS metadata files.

## Generation and verification workflow

The Python scripts use only the standard library and should be run from the repository root (they resolve paths relative to their own location). The scripts do not download anything; place eBible archives in the gitignored `source-data/` tree first.

```sh
# Optional: inspect downloaded VPL archives (all archives, or selected eBible IDs)
python tools/validate_ebible.py
python tools/validate_ebible.py engwebp

# Rebuild the localized book-name map (needs USFM archives and the fallback catalog);
# --write-config writes the local USFM download list instead, and --extract rebuilds the map
python tools/extract_book_names.py

# Regenerate every Rust data module, src/data/mod.rs, and tools/generated_manifest.json
python tools/generate_rust.py

# Regenerate NOTICE.md from translation_specs.py and generated_manifest.json
python tools/build_notice.py

# Static verification of generated data, metadata, manifest, and counts (no Rust needed)
python tools/verify_generated.py
```

- `tools/verify_generated.py` checks that `src/data/mod.rs` lists exactly the specs in order, that every module parses and matches `tools/translation_specs.py` on every embedded metadata field, that each translation's SHA-256 digest and counts match `tools/generated_manifest.json`, that chapter totals and license/coverage distributions are exact, that no module is close to GitHub's 100 MB file limit (the guard fails at 95,000,000 bytes), and that no placeholder markers remain. Any pull request that changes generated data must pass it and include the regenerated `tools/generated_manifest.json`.
- `tools/build_notice.py` fails if `tools/generated_manifest.json` is missing or lacks a translation. Always run the full generator before rebuilding `NOTICE.md`.
- Treat `tools/translation_specs.py` and `tools/build_notice.py` as the sources of truth. Never hand-edit `NOTICE.md`, `src/data/mod.rs`, or `src/data/*.rs`; every generated module starts with a generated-file header, and `verify_generated.py` enforces consistency.

## Rust formatting and testing

When a Rust toolchain is available, note that this crate targets Rust 1.70 (edition 2021) and is intentionally dependency-free. Do not add third-party dependencies. `src/lib.rs` declares `#![forbid(unsafe_code)]` and `#![deny(missing_debug_implementations)]`, so new public types must implement `Debug` and no code may introduce `unsafe`.

From the repository root:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

- `cargo test` runs the integration suite in `tests/integration.rs`, covering registry and language counts, coverage and license distributions, book/chapter/verse lookups, reference parsing, comparison, statistics, search, metadata completeness, and preservation of empty verse slots.
- Checked-in generated modules carry `#![allow(clippy::all)]`; do not rely on that to silence clippy findings in hand-written code.
- If you cannot run the Rust checks (for example, because your environment has no Rust toolchain), say so explicitly in the pull request description and list the Python checks you did run. Never claim unrun checks passed.
- Add or update tests for any hand-written Rust behavior change. For generated-data changes, rely on `tools/verify_generated.py` and note any expected count changes.

## Pull request checklist

- [ ] The change is focused and linked to an issue, or its rationale is clearly explained.
- [ ] Licensing boundaries are respected: no unvetted text or text under incompatible or unclear terms is added, embedded Bible text is not hand-edited or imported from another translation, and copyright, attribution, and trademark notices remain intact.
- [ ] Generated files were produced by the tools, not edited by hand; `src/data/*.rs`, `src/data/mod.rs`, `tools/generated_manifest.json`, and `NOTICE.md` are in sync with `tools/translation_specs.py`.
- [ ] If generated data, specs, or tooling changed, `python tools/verify_generated.py` passes, or the pull request explains why it could not be run locally.
- [ ] For a new translation: verifiable eBible VPL source, vetted license evidence, accurate copyright and attribution, a unique stable ID, localized book names, and updated count guards and tests are included.
- [ ] If hand-written Rust changed, `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` were run when a toolchain was available (or the pull request says they were not run); no new dependencies and no `unsafe` code were introduced.
- [ ] `source-data/`, `target/`, `tools/__pycache__/`, Python bytecode, and OS metadata files are not committed.
- [ ] I have the right to submit this contribution and agree that original code, tooling, and documentation contributions are licensed under MITNC-1.0 (source-available; not OSI-approved open source).
