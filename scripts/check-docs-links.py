#!/usr/bin/env python3
"""Check relative local links in first-party documentation.

External URLs and pure fragments are intentionally ignored. The checker does
not access the network and never scans vendored sources or build output.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DOC_ROOTS = [ROOT / "docs", ROOT / "templates"]
TOP_FILES = [ROOT / "README.md", ROOT / "llms.txt"]
LINK_RE = re.compile(r"!?\[[^\]]*\]\(([^)]+)\)")
SKIP_PREFIXES = ("http://", "https://", "mailto:", "tel:", "data:", "file:")
SKIP_NAMES = {".git", "target", "build", "third_party", "vendor", "node_modules"}


def documentation_files() -> list[Path]:
    files = list(TOP_FILES)
    for directory in DOC_ROOTS:
        if not directory.is_dir():
            continue
        for path in directory.rglob("*"):
            if not path.is_file():
                continue
            if any(part in SKIP_NAMES for part in path.relative_to(ROOT).parts):
                continue
            if path.suffix.lower() in {".md", ".txt"}:
                files.append(path)
    return sorted(set(files))


def local_target(link: str) -> str | None:
    target = link.strip().strip("<>")
    if not target or target.startswith("#"):
        return None
    if target.startswith(SKIP_PREFIXES):
        return None
    target = target.split("#", 1)[0].split("?", 1)[0]
    if not target:
        return None
    return target


def check_file(path: Path) -> list[str]:
    errors: list[str] = []
    text = path.read_text(encoding="utf-8")
    for raw_link in LINK_RE.findall(text):
        target = local_target(raw_link)
        if target is None:
            continue
        resolved = (path.parent / target).resolve()
        if not resolved.exists():
            errors.append(f"{path.relative_to(ROOT)} -> {raw_link}: missing {target}")
    return errors


def main() -> int:
    errors: list[str] = []
    checked = 0
    for path in documentation_files():
        checked += 1
        errors.extend(check_file(path))

    if errors:
        print("Documentation link check failed:", file=sys.stderr)
        for error in errors:
            print(f"  - {error}", file=sys.stderr)
        return 1

    print(f"Checked {checked} documentation files; all relative links exist.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
