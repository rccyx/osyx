from dataclasses import dataclass
from pathlib import Path
from typing import Optional, Protocol

from tui import console

from provisioning import appearance, branding, essentials, fonts, home, meta, mise
from provisioning.receipt import exists, forget

__all__ = ["BLOCKS", "Block", "install", "select", "uninstall"]


class Steps(Protocol):
    def install(self) -> bool: ...

    def uninstall(self) -> None: ...


@dataclass(frozen=True, slots=True)
class Block:
    name: str
    steps: Optional[Steps] = None


ROOT = Path(__file__).resolve().parent
# install order. uninstall walks it backwards.
BLOCKS = (
    Block("essentials", essentials),
    Block("system"),
    Block("networking"),
    Block("audio"),
    Block("desktop"),
    Block("terminal"),
    Block("shell"),
    Block("development"),
    Block("docker"),
    Block("login"),
    Block("wallpaper"),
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
    # essentials removes mise itself here, so this runs after mise is done.
    if changed and block.steps is not None:
        block.steps.uninstall()
    if changed:
        forget(block.name)
    # the block's packages go last, essentials holds the python3 running this.
    if (directory / "packages").is_file():
        changed = meta.uninstall(directory) or changed
    if changed:
        console.success(f"{block.name} uninstalled")
    else:
        console.info(f"{block.name} not installed")
