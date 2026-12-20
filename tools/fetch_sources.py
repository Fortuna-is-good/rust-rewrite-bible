#!/usr/bin/env python3
"""Download the eBible VPL archives needed by generate_rust.py."""

from __future__ import annotations

import argparse
import sys
import urllib.request
from pathlib import Path

from translation_specs import TRANSLATIONS

ROOT = Path(__file__).resolve().parent.parent
ZIPS = ROOT / "source-data" / "ebible_zips"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--force",
        action="store_true",
        help="download again even when the archive already exists",
    )
    args = parser.parse_args()

    ZIPS.mkdir(parents=True, exist_ok=True)
    failures = 0
    for spec in TRANSLATIONS:
        translation_id = spec.id
        ebible_id = spec.ebible_id
        destination = ZIPS / f"{ebible_id}_vpl.zip"
        if destination.exists() and not args.force:
            print(f"skip {translation_id}: {destination.name} already exists")
            continue
        url = f"https://ebible.org/Scriptures/{ebible_id}_vpl.zip"
        print(f"download {translation_id}: {url}")
        try:
            with urllib.request.urlopen(url, timeout=60) as response:
                data = response.read()
            if not data.startswith(b"PK\x03\x04"):
                raise ValueError("downloaded file is not a ZIP archive")
            destination.write_bytes(data)
        except (OSError, ValueError) as error:
            failures += 1
            print(f"FAILED {translation_id}: {error}", file=sys.stderr)

    if failures:
        print(f"finished with {failures} failed download(s)", file=sys.stderr)
        return 1
    print(f"all {len(TRANSLATIONS)} VPL archives are present")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
