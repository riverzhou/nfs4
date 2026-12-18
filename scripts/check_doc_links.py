#!/usr/bin/env python3
"""Check local Markdown link destinations in the tracked documentation.

This catches two recurring breakages:
  * relative image/file links whose target moved or was never committed;
  * Windows paths written as ``</D:/...>``.  In DSH's Web client the leading
    slash is resolved by Node's win32 ``path.resolve`` and becomes
    ``D:\\D:\\...``.  Use ``D:/...`` without the leading slash, or a relative
    target from the Markdown file's own directory.

Run from the repository root:
    python scripts/check_doc_links.py
"""

from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parents[1]


def strip_code(text: str) -> str:
    """Blank fenced blocks and inline code spans so snippets are not links."""
    lines = text.splitlines(keepends=True)
    out: list[str] = []
    fence: str | None = None
    for line in lines:
        stripped = line.lstrip()
        m = re.match(r"`{3,}|~{3,}", stripped)
        if m:
            marker = m.group(0)[0]
            if fence is None:
                fence = marker
                out.append("\n")
                continue
            if marker == fence:
                fence = None
                out.append("\n")
                continue
        if fence is not None:
            out.append("\n")
            continue
        out.append(line)
    text = "".join(out)
    # Inline code spans (single-line is how the existing docs use them).
    text = re.sub(r"(`+)[^\n]*?\1", "", text)
    return text


def targets(text: str):
    """Yield (line_number, destination) for inline links/images and definitions."""
    # `[label](<destination>)` or `[label](destination)`. Empty labels are not
    # useful links; skip them to avoid matching prose brackets.
    inline = re.compile(r"!?\[[^\]\n]+\]\((?:<([^>\n]*)>|([^\n)]*))\)")
    for m in inline.finditer(text):
        dest = m.group(1)
        if dest is None:
            dest = m.group(2).strip()
            # optional title: destination "title"
            if dest.startswith(('"', "'")):
                continue
            dest = dest.split()[0] if dest.split() else ""
        yield text.count("\n", 0, m.start()) + 1, dest
    # reference-style definitions: [label]: destination
    ref = re.compile(r"^\s*\[[^\]]+\]:\s*(\S+)\s*$", re.MULTILINE)
    for m in ref.finditer(text):
        dest = m.group(1).strip("<>")
        yield text.count("\n", 0, m.start()) + 1, dest


def main() -> int:
    files = subprocess.check_output(
        ["git", "ls-files", "*.md"], cwd=ROOT, text=True, encoding="utf-8"
    ).splitlines()
    errors: list[str] = []
    checked = 0
    for rel in files:
        path = ROOT / rel
        if not path.is_file():
            continue
        text = strip_code(path.read_text(encoding="utf-8", errors="replace"))
        for lineno, dest in targets(text):
            dest = dest.strip()
            if not dest or dest.startswith("#"):
                continue
            parsed = urlsplit(dest)
            if parsed.scheme in ("http", "https", "mailto", "data"):
                continue
            if re.match(r"^/[A-Za-z]:[\\/]", dest):
                errors.append(
                    f"{rel}:{lineno}: leading-slash Windows path {dest!r} → "
                    "path.resolve becomes D:\\D:\\...; use D:/... or a relative path"
                )
                continue
            if re.match(r"^[A-Za-z]:[\\/]", dest):
                target = Path(unquote(dest))
            else:
                target = (path.parent / unquote(dest.split("#", 1)[0])).resolve()
            checked += 1
            if not target.exists():
                errors.append(f"{rel}:{lineno}: missing local link target {dest!r}")
    print(f"checked {checked} local Markdown links in {len(files)} tracked .md files")
    for e in errors:
        print("  " + e)
    if errors:
        print(f"{len(errors)} broken documentation link(s)")
        return 1
    print("all local documentation links resolve")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
