import grp
import os
import pwd
import shutil
import subprocess
from collections.abc import Iterable
from pathlib import Path
from typing import Optional

from tui import console

from builders.command import Options, query, run
from builders.errors import BuildError

__all__ = [
    "check_host",
    "configure_seatd",
    "install_packages",
    "jobs",
    "missing_packages",
    "package_versions",
]


def check_host() -> None:
    # os-release names OSYX once branded, debian_version always names the base.
    if not Path("/etc/debian_version").read_text().startswith("13."):
        raise BuildError("Debian Trixie is required")
    if os.geteuid() == 0:
        raise BuildError("run the builder as an ordinary user with sudo")
    if not shutil.which("sudo"):
        raise BuildError("sudo is required")


def jobs() -> int:
    available = len(os.sched_getaffinity(0))
    configured = os.environ.get("BUILDER_JOBS", str(available))
    try:
        count = int(configured)
    except ValueError as error:
        raise BuildError("BUILDER_JOBS must be a positive integer") from error
    if count < 1:
        raise BuildError("BUILDER_JOBS must be positive")
    return count


def package_versions(packages: Iterable[str]) -> dict[str, str]:
    versions: dict[str, str] = {}
    for name in sorted(set(packages)):
        try:
            entry = query(
                ["dpkg-query", "-W", "-f=${db:Status-Abbrev} ${Version}", name]
            )
        except subprocess.CalledProcessError as error:
            if error.returncode != 1:
                raise
            continue
        if entry.startswith("ii "):
            versions[name] = entry.split()[-1]
    return versions


def missing_packages(packages: Iterable[str]) -> list[str]:
    requested = set(packages)
    return sorted(requested - package_versions(requested).keys())


def install_packages(packages: Iterable[str]) -> None:
    missing = missing_packages(packages)
    if not missing:
        return
    opts = Options(root=True)
    run(["apt-get", "update"], opts)
    run(
        [
            "env",
            "DEBIAN_FRONTEND=noninteractive",
            "apt-get",
            "-y",
            "--no-remove",
            "install",
            "--no-install-recommends",
            *missing,
        ],
        opts,
    )
    absent = missing_packages(missing)
    if absent:
        raise BuildError(f"missing APT packages: {', '.join(absent)}")


def configure_seatd() -> None:
    if "seatd" not in package_versions(("seatd",)):
        return
    if Path("/run/systemd/system").is_dir():
        run(["systemctl", "enable", "--now", "seatd"], Options(root=True))
    elif shutil.which("systemctl"):
        run(["systemctl", "enable", "seatd"], Options(root=True))
    user = pwd.getpwuid(os.getuid())
    group = _seat_group()
    if group is None or group.gr_gid in os.getgrouplist(user.pw_name, user.pw_gid):
        return
    run(["usermod", "-aG", group.gr_name, user.pw_name], Options(root=True))
    console.info(f"Added {user.pw_name} to {group.gr_name}. Log in again.")


def _seat_group() -> Optional[grp.struct_group]:
    socket = Path("/run/seatd.sock")
    if socket.is_socket():
        return grp.getgrgid(socket.stat().st_gid)
    for group in ("seat", "video"):
        try:
            return grp.getgrnam(group)
        except KeyError:
            continue
    return None
