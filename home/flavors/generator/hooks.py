import os
from pathlib import Path

from .config import HOOKS_DIR
from .reload import run

__all__ = ["run_hooks"]


def run_hooks(theme: str, folder: Path) -> None:
    for hook in sorted(HOOKS_DIR.glob("*")):
        if hook.is_file() and os.access(hook, os.X_OK):
            run([str(hook), theme, str(folder)])
