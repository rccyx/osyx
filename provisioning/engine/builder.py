import tempfile
from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path

from provisioning.engine.command import probe, run
from provisioning.engine.receipt import save

__all__ = ["install", "uninstall"]

ROOT = Path(__file__).resolve().parents[2]


@contextmanager
def _builders() -> Iterator[tuple[str, ...]]:
    # Hyprland can't even print its version without a runtime folder, and the OS
    # installer has no login session to make one
    with tempfile.TemporaryDirectory(prefix="osyx-runtime-") as runtime:
        yield (
            *("env", f"--chdir={ROOT}", f"XDG_RUNTIME_DIR={runtime}"),
            # uv and mise put their own tools first in PATH, a compile shouldn't see them
            "PATH=/usr/local/bin:/usr/bin:/bin",
            *("/usr/bin/python3", "-m", "builders"),
        )


def install(block: str, target: str) -> bool:
    """Build and install a target, unless it's already there and current."""
    with _builders() as builders:
        current = probe(*builders, "doctor", target).returncode == 0
        if not current:
            run(*builders, "apply", target, "--yes")
    save(block, {"target": [target]})
    return not current


def uninstall(target: str) -> None:
    with _builders() as builders:
        run(*builders, "destroy", target, "--yes")
