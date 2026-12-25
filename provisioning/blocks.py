from collections.abc import Sequence
from dataclasses import dataclass
from pathlib import Path
from typing import Optional, Protocol, runtime_checkable

from tui import console

from provisioning import appearance, branding, fonts, home
from provisioning.apps import brave, chromium, localsend, obsidian, vscode
from provisioning.compiler import gcc
from provisioning.compositor import hyprland
from provisioning.containers import docker
from provisioning.engine import meta, mise
from provisioning.engine.receipt import exists, forget
from provisioning.login import thyx
from provisioning.stt import asryx

__all__ = ["BLOCKS", "Block", "install", "places", "removable", "select", "uninstall"]


class Steps(Protocol):
    def install(self) -> bool: ...


@runtime_checkable
class Removable(Steps, Protocol):
    def uninstall(self) -> None: ...


@dataclass(frozen=True, slots=True)
class Block:
    folder: str
    name: str
    title: str
    steps: Optional[Steps] = None
    # can't be uninstalled, the OS doesn't work without it
    stays: bool = False
    # blocks that have to be there first, naming this one installs them too
    needs: tuple[str, ...] = ()

    @property
    def directory(self) -> Path:
        """The folder itself when it only holds this block, or one inside it."""
        if self.folder == self.name:
            return ROOT / self.folder
        return ROOT / self.folder / self.name

    @property
    def app(self) -> bool:
        """An app that fails never stops the OS from installing."""
        return self.folder == "apps"

    @property
    def label(self) -> str:
        if self.folder == self.name:
            return self.title
        return f"{FOLDER_TITLES.get(self.folder, self.folder)}: {self.title}"


ROOT = Path(__file__).resolve().parent
# a folder shows up by its own name, unless there's a better one
FOLDER_TITLES = {"stt": "speech to text"}

# install order, uninstall walks it backwards
BLOCKS = (
    Block("essentials", "essentials", "basic tools", stays=True),
    Block("system", "system", "system services", stays=True),
    Block("networking", "networking", "Wi-Fi and Bluetooth", stays=True),
    Block("compiler", "gcc", "GCC, takes a while", gcc),
    Block(
        "compositor", "hyprland", "Hyprland, takes a while", hyprland, needs=("gcc",)
    ),
    Block("audio", "audio", "audio"),
    Block("desktop", "desktop", "desktop tools", stays=True),
    Block("fonts", "fonts", "fonts", fonts, stays=True),
    Block("appearance", "appearance", "theme", appearance, stays=True),
    Block("home", "home", "your settings", home, needs=("appearance",), stays=True),
    Block("branding", "branding", "OSyx branding", branding, stays=True),
    Block("login", "sddm", "SDDM"),
    Block("login", "thyx", "thyx", thyx, needs=("sddm",)),
    Block("terminal", "terminal", "terminal"),
    Block("shell", "shell", "shell", stays=True),
    Block("build-tools", "build-tools", "build tools"),
    Block("runtimes", "node", "Node.js"),
    Block("runtimes", "pnpm", "pnpm"),
    Block("runtimes", "bun", "Bun"),
    Block("runtimes", "go", "Go"),
    Block("runtimes", "rust", "Rust"),
    Block("containers", "docker", "Docker", docker),
    Block("wallpaper", "wallpaper", "wallpaper", needs=("rust",)),
    Block("visualizer", "lookas", "lookas", needs=("rust",)),
    Block("stt", "asryx", "asryx", asryx, needs=("audio", "desktop", "build-tools")),
    Block("apps", "brave", "Brave", brave),
    Block("apps", "chromium", "Chromium", chromium),
    Block("apps", "vscode", "VS Code", vscode),
    Block("apps", "obsidian", "Obsidian", obsidian),
    Block("apps", "localsend", "LocalSend", localsend),
    Block("apps", "gh", "GitHub CLI"),
)


def select(names: Sequence[str], without: Sequence[str] = ()) -> tuple[Block, ...]:
    """Pick blocks or folders and what they need, or everything without names."""
    wanted = _named(names)
    left_out = _named(without)
    # what a block needs always installs before it, so one walk back finds it all
    for block in reversed(BLOCKS):
        if block.name in wanted:
            wanted.update(block.needs)

    return tuple(
        block
        for block in BLOCKS
        if (not names or block.name in wanted) and block.name not in left_out
    )


def removable(names: Sequence[str]) -> tuple[Block, ...]:
    """Pick blocks or folders to take off, never one that stays."""
    others = " ".join(block.name for block in BLOCKS if not block.stays)

    if not names:
        raise ValueError(f"name the blocks to uninstall, pick from {others}")

    wanted = _named(names)
    selected = tuple(block for block in BLOCKS if block.name in wanted)

    if core := [block.name for block in selected if block.stays]:
        raise ValueError(f"{', '.join(core)} is part of OSyx, only {others} come off")

    return selected


def places(selected: Sequence[Block]) -> list[str]:
    """Where each block is in its folder and in the whole run."""
    found: list[str] = []
    for number, block in enumerate(selected, 1):
        siblings = [other for other in selected if other.folder == block.folder]
        count = f" ({siblings.index(block) + 1} of {len(siblings)})"
        inside = count if len(siblings) > 1 else ""
        found.append(f"{block.label}{inside} [{number}/{len(selected)}]")
    return found


def _named(names: Sequence[str]) -> set[str]:
    """Turn block and folder names into block names."""
    known = {name for block in BLOCKS for name in (block.folder, block.name)}
    if unknown := sorted(set(names) - known):
        raise ValueError(
            f"unknown block {', '.join(unknown)}, pick from {' '.join(sorted(known))}"
        )
    return {
        block.name for block in BLOCKS if block.folder in names or block.name in names
    }


def install(block: Block, place: str) -> None:
    # the installer reads this line to show where it is
    console.section(f"install · {place}")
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
    console.section(f"uninstall · {block.label}")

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
