from pathlib import Path

from provisioning.command import query, root, write
from provisioning.receipt import STATE, read, save

__all__ = ["install", "uninstall"]

BRAND = Path(__file__).resolve().parents[2] / "brand"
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
    save("branding", {"diverted": [str(path) for path in DIVERTED]})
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


def uninstall() -> None:
    receipt = read("branding")
    for entry in receipt.get("diverted", []):
        path = Path(entry)
        if _diverted(path):
            root("rm", "-f", "--", str(path))
            root(
                "dpkg-divert",
                "--local",
                "--rename",
                "--divert",
                f"{path}.distrib",
                "--remove",
                str(path),
            )
    for entry in receipt.get("backups", []):
        root("cp", "-a", "--", str(BACKUP / Path(entry).name), entry)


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
    if not backup.is_file():
        save("branding", {"backups": [str(MOTD)]})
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
