import argparse
import os
import subprocess
import tarfile
from pathlib import Path
from typing import cast

from tui import console

from provisioning import blocks

FAILURES = (
    OSError,
    ValueError,
    subprocess.CalledProcessError,
    tarfile.TarError,
)
# tells the installer that the OS is fine and only apps are missing
APPS_FAILED = 3


class Arguments(argparse.Namespace):
    action: str
    blocks: list[str]
    without: list[str]


def main() -> None:
    parser = argparse.ArgumentParser(description="osyx provisioning blocks")
    parser.add_argument("action", choices=("install", "uninstall"))
    parser.add_argument(
        "blocks", nargs="*", help="blocks or folders, everything on install if none"
    )
    parser.add_argument(
        "--without",
        nargs="+",
        default=list[str](),
        help="blocks or folders to leave out of an install",
    )
    args = cast(Arguments, parser.parse_args())
    if args.without and args.action != "install":
        parser.error("--without only goes with install")
    try:
        _check_host()
        if args.action == "install":
            selected = blocks.select(args.blocks, args.without)
            console.heading("Provisioning · install")
            _install(selected, strict=bool(args.blocks))
        else:
            selected = blocks.removable(args.blocks)
            console.heading("Provisioning · uninstall")
            for block in reversed(selected):
                blocks.uninstall(block)
    except FAILURES as error:
        raise SystemExit(f"provisioning: {error}") from error


def _install(selected: tuple[blocks.Block, ...], strict: bool) -> None:
    failed: list[blocks.Block] = []
    for block, place in zip(selected, blocks.places(selected), strict=True):
        try:
            blocks.install(block, place)
        except FAILURES as error:
            if strict or not block.app:
                raise
            console.info(f"{block.name}: {error}")
            failed.append(block)
    if failed:
        for block in failed:
            console.info(f"skipped {block.title}: just install {block.name}")
        raise SystemExit(APPS_FAILED)


def _check_host() -> None:
    if os.geteuid() == 0:
        raise ValueError("run as the workstation user with sudo access")
    # os-release names OSyx once branded, debian_version always names the base.
    if not Path("/etc/debian_version").read_text().startswith("13."):
        raise ValueError("Debian 13 required")


if __name__ == "__main__":
    main()
