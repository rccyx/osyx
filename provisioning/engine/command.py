import os
import shlex
import subprocess
from pathlib import Path
from typing import Optional

from tui import console

__all__ = ["probe", "query", "root", "run", "write"]


def run(*argv: str, cwd: Optional[Path] = None) -> None:
    console.info(f"[run] {shlex.join(argv)}")
    subprocess.run(argv, check=True, cwd=cwd)


def root(*argv: str) -> None:
    run(*_sudo(argv))


def query(*argv: str) -> str:
    completed = subprocess.run(argv, capture_output=True, text=True, check=True)
    return completed.stdout.strip()


def probe(*argv: str) -> subprocess.CompletedProcess[str]:
    """Run a read-only command whose exit status is an answer, not a failure."""
    return subprocess.run(argv, capture_output=True, text=True, check=False)


def write(path: Path, text: str) -> bool:
    """Write a root-owned file, unless it already holds exactly this text."""
    if path.is_file() and path.read_text() == text:
        return False
    if not path.parent.is_dir():
        root("install", "-d", "-m755", str(path.parent))
    console.info(f"[write] {path}")
    subprocess.run(
        _sudo(("tee", str(path))),
        input=text,
        text=True,
        stdout=subprocess.DEVNULL,
        check=True,
    )
    return True


def _sudo(argv: tuple[str, ...]) -> tuple[str, ...]:
    if os.geteuid() == 0:
        return argv
    return ("sudo", "--", *argv)
