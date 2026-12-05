#!/usr/bin/env python3
"""Fail when a relative Markdown link points at a missing file."""

from __future__ import annotations

import re
import sys
from pathlib import Path
from urllib.parse import unquote

ROOT = Path(__file__).resolve().parent.parent
FILES = [ROOT / "README.md", *sorted((ROOT / "docs").glob("*.md"))]
LINK = re.compile(r"!?\[[^\]]*\]\(([^)\s]+)(?:\s+[^)]*)?\)")
SKIP = ("http://", "https://", "mailto:", "#", "/")


def check(md: Path) -> list[str]:
    errors = []
    for match in LINK.finditer(md.read_text(encoding="utf-8")):
        target = unquote(match.group(1)).split("#", 1)[0]
        if not target or target.startswith(SKIP):
            continue
        path = (md.parent / target).resolve()
        if not path.exists():
            errors.append(f"{md.relative_to(ROOT)}: {target}")
    return errors


def main() -> int:
    errors = [error for md in FILES for error in check(md)]
    for error in errors:
        print(f"broken link: {error}")
    print(f"checked {len(FILES)} files, {len(errors)} broken link(s)")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
