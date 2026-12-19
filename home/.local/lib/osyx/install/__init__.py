import subprocess
from pathlib import Path

SUFFIXES = (
    ".tar.gz",
    ".tar.xz",
    ".tar.bz2",
    ".tar.zst",
    ".tgz",
    ".tbz2",
    ".tzst",
    ".tar",
    ".zip",
    ".7z",
    ".deb",
    ".appimage",
)


class InstallError(Exception):
    pass


def suffix_of(path: Path) -> str:
    name = path.name.lower()
    return next((suffix for suffix in SUFFIXES if name.endswith(suffix)), "")


def run(command: list[str]) -> None:
    try:
        subprocess.run(command, check=True)
    except FileNotFoundError as error:
        program = command[0]
        if program == "bsdtar":
            raise InstallError(
                "7z extraction requires bsdtar from libarchive-tools"
            ) from error
        raise InstallError(f"{program} is required") from error
    except subprocess.CalledProcessError as error:
        raise InstallError(
            f"{command[0]} exited with status {error.returncode}"
        ) from error
