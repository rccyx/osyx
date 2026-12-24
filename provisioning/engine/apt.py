from collections.abc import Iterable
from pathlib import Path

from provisioning.engine.command import probe, root

__all__ = ["installed", "release", "sources", "unowned"]

# where an apt source declaration can leave its list and signing key.
WATCHED = (
    Path("/etc/apt/sources.list.d"),
    Path("/etc/apt/keyrings"),
    Path("/etc/apt/trusted.gpg.d"),
    Path("/usr/share/keyrings"),
)


def installed(packages: Iterable[str]) -> set[str]:
    names = sorted(set(packages))
    if not names:
        return set()
    completed = probe(
        "dpkg-query", "-W", "-f=${Package}\t${db:Status-Abbrev}\n", *names
    )
    # dpkg-query exits 1 when some names are unknown, which is an answer.
    if completed.returncode not in (0, 1):
        completed.check_returncode()
    rows = (line.split("\t") for line in completed.stdout.splitlines())
    return {row[0] for row in rows if len(row) == 2 and row[1].startswith("ii")}


def release(packages: Iterable[str]) -> None:
    """Hand packages back to apt so it removes them once nothing needs them."""
    present = sorted(installed(packages))
    if not present:
        return
    root("apt-mark", "auto", *present)
    root(
        "env",
        "DEBIAN_FRONTEND=noninteractive",
        "apt-get",
        "-y",
        "autoremove",
        "--purge",
    )


def sources() -> set[str]:
    return {
        str(path)
        for directory in WATCHED
        if directory.is_dir()
        for path in directory.iterdir()
        if path.is_file()
    }


def unowned(paths: Iterable[str]) -> list[str]:
    names = sorted(paths)
    if not names:
        return []
    completed = probe("dpkg-query", "-S", *names)
    owned = {
        line.split(": ", 1)[1] for line in completed.stdout.splitlines() if ": " in line
    }
    return [name for name in names if name not in owned]
