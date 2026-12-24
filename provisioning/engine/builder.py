from pathlib import Path

from provisioning.engine.command import probe, run
from provisioning.engine.receipt import save

__all__ = ["install", "uninstall"]

ROOT = Path(__file__).resolve().parents[2]
# uv and mise put their own tools first in PATH, a compile shouldn't see them
BUILDERS = (
    *("env", f"--chdir={ROOT}", "PATH=/usr/local/bin:/usr/bin:/bin"),
    *("/usr/bin/python3", "-m", "builders"),
)


def install(block: str, target: str) -> bool:
    """Build and install a target, unless it's already there and current."""
    current = probe(*BUILDERS, "doctor", target).returncode == 0
    if not current:
        run(*BUILDERS, "apply", target, "--yes")
    save(block, {"target": [target]})
    return not current


def uninstall(target: str) -> None:
    run(*BUILDERS, "destroy", target, "--yes")
