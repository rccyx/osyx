from collections.abc import Sequence
from dataclasses import dataclass
from pathlib import Path
from typing import Optional, Protocol, runtime_checkable

from tui import console

from provisioning.apps import brave, chromium, localsend, obsidian, vscode
from provisioning.core import (
    appearance,
    asryx,
    branding,
    docker,
    fonts,
    gcc,
    home,
    hyprland,
    thyx,
)
from provisioning.engine import meta, mise
from provisioning.engine.receipt import exists, forget

__all__ = ["BLOCKS", "Block", "install", "removable", "select", "uninstall"]


class Steps(Protocol):
    def install(self) -> bool: ...


@runtime_checkable
class Removable(Steps, Protocol):
    def uninstall(self) -> None: ...


@dataclass(frozen=True, slots=True)
class Block:
    name: str
    # the installer's screen says "Installing <title>".
    title: str
    steps: Optional[Steps] = None
    # Optional blocks can come off for your own setup. The rest is the OS.
    optional: bool = False
    # Extras are other people's apps. One failing never stops the OS from installing.
    extra: bool = False

    @property
    def directory(self) -> Path:
        return ROOT / ("apps" if self.extra else "core") / self.name


ROOT = Path(__file__).resolve().parent

# Install order. Uninstall walks it backwards.
BLOCKS = (
    Block("essentials", "basic tools"),
    Block("system", "system services"),
    Block("networking", "Wi-Fi and Bluetooth"),
    Block("audio", "sound", optional=True),
    Block("desktop", "desktop tools"),
    Block("terminal", "terminal", optional=True),
    Block("shell", "shell"),
    Block("development", "developer tools", optional=True),
    Block("docker", "Docker", docker, optional=True),
    Block("login", "login service", optional=True),
    Block("wallpaper", "wallpaper engine", optional=True),
    Block("lookas", "audio visualizer", optional=True),
    Block("fonts", "fonts", fonts),
    Block("appearance", "theme", appearance),
    Block("home", "your settings", home),
    Block("branding", "OSyx branding", branding),
    # GCC builds Hyprland, so it comes first.
    Block("gcc", "compiler, takes a while", gcc, optional=True),
    Block("hyprland", "window manager, takes a while", hyprland, optional=True),
    Block("asryx", "speech recognition", asryx, optional=True),
    Block("thyx", "login screen", thyx, optional=True),
    Block("brave", "Brave browser", brave, optional=True, extra=True),
    Block("chromium", "Chromium browser", chromium, optional=True, extra=True),
    Block("vscode", "VS Code", vscode, optional=True, extra=True),
    Block("obsidian", "Obsidian notes", obsidian, optional=True, extra=True),
    Block(
        "localsend",
        "LocalSend file sharing",
        localsend,
        optional=True,
        extra=True,
    ),
)


def select(names: list[str], without: Sequence[str] = ()) -> tuple[Block, ...]:
    """Pick named blocks in install order, or every block when none are named."""
    known = [block.name for block in BLOCKS]

    if unknown := sorted({*names, *without} - set(known)):
        raise ValueError(
            f"unknown block {', '.join(unknown)}, pick from {' '.join(known)}"
        )

    return tuple(
        block
        for block in BLOCKS
        if (not names or block.name in names) and block.name not in without
    )


def removable(names: list[str]) -> tuple[Block, ...]:
    """Pick named optional blocks. The rest is the OS and stays."""
    optional = " ".join(block.name for block in BLOCKS if block.optional)

    if not names:
        raise ValueError(f"name the blocks to uninstall, pick from {optional}")

    selected = select(names)

    if core := [block.name for block in selected if not block.optional]:
        raise ValueError(f"{', '.join(core)} is part of OSyx, only {optional} come off")

    return selected


def install(block: Block, place: str) -> None:
    # The installer reads this line to show where it is.
    console.section(f"install · {block.title} ({place})")
    console.info(f"[block] {block.name}")

    directory = block.directory
    changed = (directory / "packages").is_file() and meta.install(directory)

    if (directory / "mise.toml").is_file():
        changed = mise.install(directory) or changed

    if block.steps is not None:
        changed = block.steps.install() or changed

    if changed:
        console.success(f"{block.name} installed")
    else:
        console.info(f"{block.name} already installed")


def uninstall(block: Block) -> None:
    console.section(f"uninstall · {block.name}")

    directory = block.directory
    changed = exists(block.name)

    if changed and (directory / "mise.toml").is_file():
        mise.uninstall(directory)

    if changed and isinstance(block.steps, Removable):
        block.steps.uninstall()

    if changed:
        forget(block.name)

    if (directory / "packages").is_file():
        changed = meta.uninstall(directory) or changed

    if changed:
        console.success(f"{block.name} uninstalled")
    else:
        console.info(f"{block.name} not installed")
