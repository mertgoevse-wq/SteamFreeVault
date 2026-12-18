"""Synchronize the banner, top heading, and pre-release version across root READMEs."""

from __future__ import annotations

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TARGET_VERSION = "2.0.0-beta.1"

BANNER_SNIPPET = (
    '<p align="center">\n'
    '  <img src="./assets/brand/readme-banner.png" alt="Project Aurora: Universal Gaming Vault" width="100%">\n'
    "</p>\n\n"
)

H1_RE = re.compile(
    r"^#\s+(?:[^A-Za-z0-9\s#<]+\s+)?(?:Project Aurora\s*[—–:-]\s*)*SteamFreeVault"
    r"(?:\s+v?\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?)?[ \t]*(?=\r?$)",
    re.MULTILINE,
)

BANNER_ALT_RE = re.compile(
    r'(<img\b[^>]*\bsrc=["\']\./assets/brand/readme-banner\.png["\'][^>]*\balt=["\'])'
    r"Project Aurora\s*[—–]\s*"
)

SUBTITLE_RE = re.compile(r"(<strong>\s*)Project Aurora\s*[—–]\s*")


def update_readme_content(content: str, version: str = TARGET_VERSION) -> str:
    """Normalize banner, H1 title, subtitle punctuation, and version idempotently."""
    updated = H1_RE.sub(f"# Project Aurora: SteamFreeVault v{version}", content, count=1)
    updated = BANNER_ALT_RE.sub(r"\1Project Aurora: ", updated)
    updated = SUBTITLE_RE.sub(r"\1Project Aurora: ", updated)

    if "./assets/brand/readme-banner.png" not in updated:
        if updated.startswith('<div align="center">'):
            lines = updated.splitlines(keepends=True)
            lines.insert(1, "\n" + BANNER_SNIPPET)
            updated = "".join(lines)
        else:
            updated = BANNER_SNIPPET + updated

    return updated


def update_readmes(root: Path = ROOT, version: str = TARGET_VERSION) -> list[Path]:
    """Update all root README*.md files under `root` and return modified paths."""
    changed: list[Path] = []
    for path in sorted(root.glob("README*.md")):
        original = path.read_text(encoding="utf-8")
        updated = update_readme_content(original, version=version)
        if updated != original:
            path.write_text(updated, encoding="utf-8")
            changed.append(path)
            print(f"Updated {path.name}")
        else:
            print(f"Unchanged {path.name}")
    return changed


def main() -> int:
    update_readmes()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
