#!/usr/bin/env python3
"""Fail when a source file gets too long to read in one go."""

import os
import sys
from pathlib import Path

LIMIT = 350
SUFFIXES = (".c", ".h", ".cpp", ".hpp", ".qml", ".rs", ".py", "tsx", "ts", "js", ".lua")
SKIPPED = {"build", "target", "vendor"}


def main() -> None:
    status = 0
    for root in sys.argv[1:] or ["."]:
        for folder, folders, files in os.walk(root):
            # hidden folders are downloads and caches, a .git inside means a submodule
            folders[:] = [
                name
                for name in folders
                if name not in SKIPPED
                and not name.startswith(".")
                and not (Path(folder) / name / ".git").exists()
            ]
            for name in files:
                path = Path(folder) / name
                if name.endswith(SUFFIXES) and path.is_file():
                    lines = len(path.read_bytes().splitlines())
                    if lines > LIMIT:
                        print(f"{path}: {lines} lines, the limit is {LIMIT}")
                        status = 1
    raise SystemExit(status)


if __name__ == "__main__":
    main()
