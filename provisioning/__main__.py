import argparse
import os
import subprocess
import tarfile
from pathlib import Path
from typing import cast

from tui import console

from provisioning import blocks


class Arguments(argparse.Namespace):
    action: str
    blocks: list[str]


def main() -> None:
    parser = argparse.ArgumentParser(description="osyx provisioning blocks")
    parser.add_argument("action", choices=("install", "uninstall"))
    parser.add_argument(
        "blocks", nargs="*", help="block names, every block on install if none"
    )
    args = cast(Arguments, parser.parse_args())
    try:
        _check_host()
        if args.action == "install":
            selected = blocks.select(args.blocks)
            console.heading("Provisioning · install")
            for block in selected:
                blocks.install(block)
        else:
            selected = blocks.removable(args.blocks)
            console.heading("Provisioning · uninstall")
            for block in reversed(selected):
                blocks.uninstall(block)
    except (
        OSError,
        ValueError,
        subprocess.CalledProcessError,
        tarfile.TarError,
    ) as error:
        raise SystemExit(f"provisioning: {error}") from error


def _check_host() -> None:
    if os.geteuid() == 0:
        raise ValueError("run as the workstation user with sudo access")
    # os-release names OSYX once branded, debian_version always names the base.
    if not Path("/etc/debian_version").read_text().startswith("13."):
        raise ValueError("Debian 13 required")


if __name__ == "__main__":
    main()
