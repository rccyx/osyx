import argparse
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

# keep each manager's own listing so scoped names and version strings survive intact.
LISTINGS = {
    "apt": ("apt-mark", "showmanual"),
    "cargo": ("cargo", "install", "--list"),
    "rustup": ("rustup", "toolchain", "list", "--verbose"),
    "npm": ("npm", "ls", "--global", "--depth=0"),
    "pnpm": ("pnpm", "list", "--global", "--depth=0"),
    "bun": ("bun", "pm", "ls", "-g"),
    "nix": ("nix", "profile", "list"),
    # an activated virtualenv mustn't change the system inventory.
    "pip": ("/usr/bin/pip3", "list", "--format=freeze", "--disable-pip-version-check"),
    "pipx": ("pipx", "list", "--short"),
    "uv": ("uv", "tool", "list"),
}


def inventory(command: tuple[str, ...]) -> str:
    output = subprocess.check_output(command, text=True)
    if command[0] != "apt-mark" or not output.strip():
        return output

    # dpkg-query without names would list every dependency on the machine.
    return subprocess.check_output(
        ["dpkg-query", "-W", *output.splitlines()], text=True
    )


def main() -> int:
    argparse.ArgumentParser(
        description="Write package lists to ~/synced-packages/."
    ).parse_args()
    directory = Path.home() / "synced-packages"
    directory.mkdir(mode=0o700, exist_ok=True)
    failed = False
    with tempfile.TemporaryDirectory(dir=directory) as scratch:
        for name, command in LISTINGS.items():
            destination = directory / f"{name}.txt"
            try:
                if not shutil.which(command[0]):
                    destination.unlink(missing_ok=True)
                    continue
                temporary = Path(scratch) / destination.name
                temporary.write_text(inventory(command))
                temporary.replace(destination)
            except (OSError, subprocess.CalledProcessError) as error:
                print(f"syncer: {name}: {error}", file=sys.stderr)
                failed = True
    return int(failed)
