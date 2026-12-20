from dataclasses import dataclass
from pathlib import Path
from typing import Optional, Protocol

from tui import console

from provisioning import appearance, branding, fonts, home, meta, mise
from provisioning.receipt import exists, forget

__all__ = ["BLOCKS", "Block", "install", "removable", "select", "uninstall"]


class Steps(Protocol):
    def install(self) -> bool: ...


@dataclass(frozen=True, slots=True)
class Block:
    name: str
    steps: Optional[Steps] = None
    # optional blocks can come off for your own setup. the rest is the OS.
    optional: bool = False


ROOT = Path(__file__).resolve().parent
# install order. uninstall walks it backwards.
BLOCKS = (
    Block("essentials"),
    Block("system"),
    Block("networking"),
    Block("audio", optional=True),
    Block("desktop"),
    Block("terminal", optional=True),
    Block("shell"),
    Block("development", optional=True),
    Block("docker", optional=True),
    Block("login", optional=True),
    Block("wallpaper", optional=True),
    Block("fonts", fonts),
    Block("appearance", appearance),
    Block("home", home),
    Block("branding", branding),
)


def select(names: list[str]) -> tuple[Block, ...]:
    """Pick the named blocks in install order, or every block when none are named."""
    known = [block.name for block in BLOCKS]
    if unknown := sorted(set(names) - set(known)):
        raise ValueError(
            f"unknown block {', '.join(unknown)}, pick from {' '.join(known)}"
        )
    return tuple(block for block in BLOCKS if not names or block.name in names)


def removable(names: list[str]) -> tuple[Block, ...]:
    """Pick the named optional blocks. The rest is the OS and stays."""
    optional = " ".join(block.name for block in BLOCKS if block.optional)
    if not names:
        raise ValueError(f"name the blocks to uninstall, pick from {optional}")
    selected = select(names)
    if core := [block.name for block in selected if not block.optional]:
        raise ValueError(f"{', '.join(core)} is part of OSyx, only {optional} come off")
    return selected


def install(block: Block) -> None:
    console.section(f"install · {block.name}")
    directory = ROOT / block.name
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
    directory = ROOT / block.name
    changed = exists(block.name)
    if changed and (directory / "mise.toml").is_file():
        mise.uninstall(directory)
    if changed:
        forget(block.name)
    if (directory / "packages").is_file():
        changed = meta.uninstall(directory) or changed
    if changed:
        console.success(f"{block.name} uninstalled")
    else:
        console.info(f"{block.name} not installed")
