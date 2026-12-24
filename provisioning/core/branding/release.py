from pathlib import Path

from provisioning.engine.command import query, root, write
from provisioning.engine.receipt import STATE

__all__ = ["install"]

BRAND = Path(__file__).resolve().parents[3] / "brand"
OS_RELEASE = Path("/usr/lib/os-release")
ISSUE = Path("/etc/issue")
ISSUE_NET = Path("/etc/issue.net")
MOTD = Path("/etc/motd")
# base-files owns these, so a point release would quietly restore Debian's.
DIVERTED = (OS_RELEASE, ISSUE, ISSUE_NET)
BACKUP = STATE / "branding/backup"
URL = "https://github.com/rccyx/osyx"


def install() -> bool:
    version = (BRAND / "VERSION").read_text().strip()
    codename = (BRAND / "CODENAME").read_text().strip()
    diverted = [_divert(path) for path in DIVERTED]
    stock = _stock(OS_RELEASE).get("VERSION_CODENAME", "")
    written = [
        write(
            OS_RELEASE, _os_release(version, codename) + f"DEBIAN_CODENAME={stock}\n"
        ),
        write(ISSUE, f"OSyx {version} \\n \\l\n\n"),
        write(ISSUE_NET, f"OSyx {version}\n"),
        MOTD.is_file() and _motd(),
    ]
    return any(diverted) or any(written)


def _os_release(version: str, codename: str) -> str:
    return (
        f'PRETTY_NAME="OSyx {version} ({codename})"\n'
        'NAME="OSyx"\n'
        f'VERSION_ID="{version}"\n'
        f'VERSION="{version} ({codename})"\n'
        f"VERSION_CODENAME={codename.lower()}\n"
        "ID=osyx\n"
        "ID_LIKE=debian\n"
        "LOGO=osyx\n"
        f'HOME_URL="{URL}"\n'
        f'SUPPORT_URL="{URL}"\n'
        f'BUG_REPORT_URL="{URL}/issues"\n'
    )


def _motd() -> bool:
    backup = BACKUP / MOTD.name
    # Debian's motd is kept once, so every run rewrites from the original.
    if not backup.is_file():
        root("install", "-d", "-m755", str(BACKUP))
        root("cp", "-a", "--", str(MOTD), str(backup))
    return write(MOTD, backup.read_text().replace("Debian GNU/Linux", "OSyx"))


def _divert(path: Path) -> bool:
    if _diverted(path):
        return False
    root(
        "dpkg-divert",
        "--local",
        "--rename",
        "--divert",
        f"{path}.distrib",
        "--add",
        str(path),
    )
    return True


def _diverted(path: Path) -> bool:
    return query("dpkg-divert", "--truename", str(path)) != str(path)


def _stock(path: Path) -> dict[str, str]:
    """Read the os-release fields Debian shipped, from the diverted copy."""
    original = Path(query("dpkg-divert", "--truename", str(path)))
    pairs = (
        line.split("=", 1) for line in original.read_text().splitlines() if "=" in line
    )
    return {key: value.strip('"') for key, value in pairs}
