# Security Policy

## Supported versions

| Version | Supported |
| --- | --- |
| `0.1.0` and the current `0.1.x` source line | Yes |
| Older commits, forks, and modified local copies | Best effort only |

Security fixes are made on the current `0.1.x` source line (the crate version in `Cargo.toml` is `0.1.0`). This is a source-only project: no compiled binaries or build artifacts are distributed from this repository, so there is no binary patch process. Fixes are picked up by rebuilding from the latest source or through downstream packagers. If you are reporting a problem in a packaged build, please also notify that distributor.

## Reporting a vulnerability

**Do not open a public GitHub issue, discussion, or pull request for a suspected security vulnerability.** Public reports disclose the problem before a fix is available.

Please use GitHub's private vulnerability reporting for this repository:

1. Open the repository's **Security** tab on GitHub and select **Report a vulnerability** to start a private GitHub Security Advisory.
2. Describe the affected version or commit, the impacted component, a minimal reproduction (a CLI command or a short library call), the security impact, and any suggested fix.
3. Include only the information needed to reproduce the issue. Redact secrets, personal data, and unrelated content.

If private reporting is not available in your environment or mirror, open a minimal public issue asking the maintainers to enable a private channel, without including any vulnerability details.

The project does not currently list a dedicated security email address or PGP key. Please use the GitHub Security Advisory flow above rather than sending sensitive details through unofficial channels.

## Scope

### In scope

- **Reference parser** (`src/reference.rs`): malformed or hostile reference strings, book names, numeric orders, and chapter/verse ranges that cause panics, excessive CPU or memory use, incorrect validation, or unexpected parsing behavior.
- **Search** (`src/search.rs`): untrusted queries, options, limits, or filters that cause panics, unbounded resource consumption, incorrect filtering, or unsafe or incorrect matching.
- **Registry and library API** (`src/registry.rs`, `src/model.rs`, `src/lib.rs`): translation selection and resolution, validation, book/chapter/verse lookups, comparison, and statistics that accept invalid input, panic, or return inconsistent results.
- **CLI** (`src/main.rs`, `rust-bible` binary): argument and option parsing, reference handling, exit codes, and output/error handling on untrusted input. The CLI performs no network or filesystem I/O; it reads command-line arguments and writes results or errors to the terminal.
- **Embedded data** (`src/data/*.rs`, `tools/translation_specs.py`, `tools/generated_manifest.json`): tampered, corrupted, or inconsistent embedded text or metadata; missing or altered copyright, license, or attribution metadata; incorrect data generation; or invalid text assumptions in the runtime.
- **Generation and verification tooling** (`tools/`): defects in `tools/generate_rust.py`, `tools/extract_book_names.py`, `tools/build_notice.py`, or `tools/verify_generated.py` that could silently produce corrupted data, bypass verification, mishandle untrusted archives, or cause incorrect or improperly attributed output to be committed.
- **Supply chain**: the crate is intentionally dependency-free. Issues that could introduce unintended dependencies or undermine the reproducibility and integrity of the generated source are in scope.

### Out of scope

- Bible text wording, punctuation, versification, or translation licensing questions. These are handled through [CONTRIBUTING.md](CONTRIBUTING.md) and the attribution process in [NOTICE.md](NOTICE.md), not as security reports.
- Vulnerabilities in third-party software not maintained here, such as the Rust toolchain, Python runtime, operating system, Git, GitHub, or downstream packagers.
- Findings that require modifying your own local source, binary, or build toolchain, or that rely on a trusted operator deliberately passing malicious arguments to their own local copy.
- Resource exhaustion that affects only the person running the CLI with their own trusted input.
- Social engineering, spam, or physical access attacks.

## What to expect

This is a volunteer-maintained open-source project, so responses are best effort and no fixed service-level guarantee is offered. Maintainers aim to:

- acknowledge a private report within a few business days;
- triage the report, confirm affected versions, and request any missing reproduction details;
- keep the reporter informed while investigating and coordinate a fix and disclosure timeline;
- credit the reporter in the published advisory if they wish.

Please keep the report private until a fix has been released or maintainers agree on a disclosure date. Do not access other users' data or systems, disrupt services (including eBible.org or GitHub), or test beyond your own local copy of this project. Good-faith research that follows this policy and avoids privacy violations, data destruction, and service disruption is welcome.
