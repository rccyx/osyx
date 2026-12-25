from tui import console

from provisioning.engine import builder

__all__ = ["install", "uninstall"]


def install() -> bool:
    return builder.install("hyprland", "hypr")


def uninstall() -> None:
    builder.uninstall("hypr")
    console.info("no desktop is left, install another one before logging out")
