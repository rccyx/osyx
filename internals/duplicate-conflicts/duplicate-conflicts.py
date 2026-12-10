import hashlib
import os
import re
import subprocess
import sys
from enum import IntEnum
from pathlib import Path

from tui import console


class Exit(IntEnum):
    OK = 0
    DUPLICATES = 1


EXCLUDE_RE: re.Pattern[str] = re.compile(
    r"""(?x)(
        ^\.git/|
        ^\.gnupg/|
        ^\.ssh/|
        \.gpg$|
        ^\.exported/|
        ^\.local/share/|
        ^\.wallpapers/|
        ^\.icons/|
        ^\.themes/|
        ^dircolors/|
        /themes/|
        ^\.terminfo/|
        \.png$|\.jpg$|\.jpeg$|\.webp$|\.gif$|\.ico$|
        \.ttf$|\.otf$|\.woff2?$|
        \.pdf$|\.zip$|\.tar$|\.gz$|\.7z$|\.rar$
    )"""
)

FOCUS_RE: re.Pattern[str] = re.compile(
    r"""(?x)(
        ^config/|
        ^packages/flavors/|
        ^provisioning/|
        ^scripts/|
        ^\.vscode/|
        ^\.storybook/|
        ^README\.md$
    )"""
)


def git_ls() -> list[str]:
    records = subprocess.check_output(["git", "ls-files", "--stage", "-z"])
    files: list[str] = []
    for record in records.split(b"\0"):
        if not record:
            continue
        metadata, path = record.split(b"\t", 1)
        mode, _, stage = metadata.split()
        if mode in (b"120000", b"160000") or stage != b"0":
            continue
        files.append(os.fsdecode(path))
    return files


def hash_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def collect_groups(files: list[str]) -> dict[str, list[str]]:
    groups: dict[str, list[str]] = {}

    for f in files:
        try:
            data = Path(f).read_bytes()
        except (FileNotFoundError, IsADirectoryError):
            continue
        if not data:
            continue

        h: str = hash_bytes(data)
        groups.setdefault(h, []).append(f)

    return groups


def find_duplicates(groups: dict[str, list[str]]) -> list[tuple[str, list[str]]]:
    return [(h, fs) for h, fs in groups.items() if len(fs) > 1]


def main() -> Exit:
    files: list[str] = git_ls()
    files = [f for f in files if not EXCLUDE_RE.search(f)]
    files = [f for f in files if FOCUS_RE.search(f)]

    groups: dict[str, list[str]] = collect_groups(files)
    dupes: list[tuple[str, list[str]]] = find_duplicates(groups)

    if dupes:
        console.error("Exact duplicate content found")
        for h, fs in dupes:
            console.section(f"sha256:{h}")
            for f in fs:
                console.info(f"  {f}")
        return Exit.DUPLICATES

    console.success("No duplicate content in focused config set")
    return Exit.OK


if __name__ == "__main__":
    sys.exit(main())
