from __future__ import annotations

from datetime import datetime
from pathlib import Path

from tui import console

from syncer.execution import Command, run

__all__ = ["git_sync"]


def git_sync(pkg_dir: Path, push: bool = False) -> None:
    if not (pkg_dir / ".git").is_dir():
        return
    console.info(f"Git: {('pushing' if push else 'pulling')} in {pkg_dir}")
    if push:
        run(Command(("git", "add", "-A"), cwd=pkg_dir))
        r = run(Command(("git", "status", "--porcelain"), cwd=pkg_dir))
        if r:
            run(
                Command(
                    ("git", "commit", "-m", f"sync: {datetime.now().isoformat()}"),
                    cwd=pkg_dir,
                )
            )
            run(Command(("git", "push"), cwd=pkg_dir))
            console.success("Changes pushed to packages repo")
        else:
            console.info("No changes to commit")
    else:
        run(Command(("git", "pull", "--ff-only"), cwd=pkg_dir))
        console.success("Pulled latest packages snapshot")
