import os
import shutil
from pathlib import Path

from provisioning.receipt import read, save

__all__ = ["install", "uninstall"]

HOME = Path.home()
# everything mise keeps for this account when bootstrap is what installed it.
MISE = (
    HOME / ".local/share/mise",
    HOME / ".local/state/mise",
    HOME / ".cache/mise",
)
CONFIG = HOME / ".config/mise"


def install() -> bool:
    # bootstrap exports this only when it downloaded mise onto a machine without it.
    if os.environ.get("OSYX_MISE") != "installed" or read("essentials").get("mise"):
        return False
    save("essentials", {"mise": ["installed"]})
    return True


def uninstall() -> None:
    if not read("essentials").get("mise"):
        return
    (HOME / ".local/bin/mise").unlink(missing_ok=True)
    for directory in MISE:
        if directory.exists():
            shutil.rmtree(directory)
    (CONFIG / "conf.d/osyx-essentials.toml").unlink(missing_ok=True)
    for directory in (CONFIG / "conf.d", CONFIG):
        if directory.is_dir() and not any(directory.iterdir()):
            directory.rmdir()
