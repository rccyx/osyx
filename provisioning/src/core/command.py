import os
import subprocess
from collections.abc import Sequence
from pathlib import Path


def run(command: Sequence[str | Path], *, capture: bool = False) -> str:
    completed = subprocess.run(
        command,
        check=True,
        stdout=subprocess.PIPE if capture else None,
        encoding="utf-8",
        errors="surrogateescape",
        env={**os.environ, "LC_ALL": "C", "DEBIAN_FRONTEND": "noninteractive"},
    )
    return completed.stdout if capture else ""
