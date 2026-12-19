import os
import shutil
import subprocess
import sys
from dataclasses import dataclass, field
from pathlib import Path

from .workspace import (
    SERVICES,
    cli,
    compilation_database,
    configure,
    members,
    require_user,
    select,
)


@dataclass(frozen=True, slots=True)
class Needs:
    # a program on PATH, or an absolute path to a file, mapped to its package
    tools: dict[str, str] = field(default_factory=dict)
    # a pkg-config module mapped to the package shipping its headers
    libraries: dict[str, str] = field(default_factory=dict)


# every component builds with these
SHARED = Needs(
    tools={
        "cc": "build-essential",  # gcc, make and the libc headers
        "cmake": "cmake",  # the build system
        "ninja": "ninja-build",  # cmake's build backend
    }
)

# every component installed as a systemd user unit
SERVICE = Needs(
    tools={
        "systemctl": "systemd",  # enables and restarts the unit
        "/usr/bin/notify-send": "libnotify-bin",  # sends desktop notifications
    }
)

# sd-bus, how controls and services talk to the desktop and its daemons
SD_BUS = {"libsystemd": "libsystemd-dev"}

LIBVIRT_DRIVERS = "/usr/lib/x86_64-linux-gnu/libvirt/connection-driver"

REQUIREMENTS: dict[str, Needs] = {
    "audio": Needs(
        libraries={
            **SD_BUS,
            "libpulse": "libpulse-dev",  # PulseAudio client API for sinks
        }
    ),
    "battery": Needs(
        tools={"/usr/libexec/upowerd": "upower"},  # reports battery state
        libraries=SD_BUS,
    ),
    "efficiency": Needs(
        tools={
            "powerprofilesctl": "power-profiles-daemon",  # the profile it switches
        },
        libraries=SD_BUS,
    ),
    "focus": Needs(
        tools={"mako": "mako-notifier"},  # the notification daemon it silences
        libraries=SD_BUS,
    ),
    "heat": Needs(libraries=SD_BUS),
    "network": Needs(libraries=SD_BUS),
    "pressure": Needs(libraries=SD_BUS),
    "usb": Needs(libraries=SD_BUS),
    "secrets-sync": Needs(
        tools={
            "/usr/bin/git": "git",  # commits and pushes the secrets
            "/usr/bin/gpg": "gnupg",  # checks files are encrypted to the key
            "/usr/bin/gpgsplit": "gnupg-utils",  # splits OpenPGP packets
            "ssh": "openssh-client",  # git's transport to the remote
        }
    ),
    "vm": Needs(
        tools={
            "/usr/sbin/libvirtd": "libvirt-daemon",  # per-user daemon that runs VMs
            f"{LIBVIRT_DRIVERS}/libvirt_driver_qemu.so": (
                "libvirt-daemon-driver-qemu"  # lets libvirt drive QEMU
            ),
            f"{LIBVIRT_DRIVERS}/libvirt_driver_storage.so": (
                "libvirt-daemon-driver-storage"  # creates the virtual disks
            ),
            "qemu-system-x86_64": "qemu-system-x86",  # runs the guest on KVM
            "/usr/lib/x86_64-linux-gnu/qemu/ui-sdl.so": (
                "qemu-system-gui"  # QEMU's SDL window
            ),
            "qemu-img": "qemu-utils",  # libvirt formats qcow2 disks with it
            "/usr/share/OVMF/OVMF_CODE_4M.fd": "ovmf",  # UEFI firmware
        },
        libraries={"libvirt": "libvirt-dev"},  # the C API vm links against
    ),
}

# only for `just setup`: format, lint and analyze
DEV = Needs(
    tools={
        "gcc": "gcc",  # GCC's static analyzer
        # pinned to 21 so every machine formats and lints the same
        "/usr/lib/llvm-21/bin/clang-format": "clang-format-21",
        "/usr/lib/llvm-21/bin/clang-tidy": "clang-tidy-21",
        "cppcheck": "cppcheck",  # a second C static analyzer
    }
)

# lints package/ itself, which only the whole workspace checks
PYTHON = Needs(
    tools={
        "mypy": "mypy",  # strict type checks
        "ruff": "ruff",  # formatting and lints
    }
)


def required(scope: str, dev: bool) -> Needs:
    tools = dict(SHARED.tools)
    libraries: dict[str, str] = {}
    for name in members(scope):
        tools |= REQUIREMENTS[name].tools
        libraries |= REQUIREMENTS[name].libraries
        if name in SERVICES:
            tools |= SERVICE.tools
    if dev:
        tools |= DEV.tools
        if scope == "all":
            tools |= PYTHON.tools
        # CI sets the compiler under test, gcc or clang-21
        if compiler := os.environ.get("CC"):
            tools[compiler] = compiler
    if libraries:
        tools["pkg-config"] = "pkgconf"
    return Needs(tools, libraries)


def _present(tool: str) -> bool:
    if tool.startswith("/"):
        return Path(tool).exists()
    return shutil.which(tool) is not None


def missing_packages(scope: str, dev: bool) -> set[str]:
    needs = required(scope, dev)
    missing = {package for tool, package in needs.tools.items() if not _present(tool)}
    for library, package in needs.libraries.items():
        if (
            "pkgconf" in missing
            or subprocess.run(
                ["pkg-config", "--exists", library], check=False
            ).returncode
        ):
            missing.add(package)
    return missing


def install_dependencies(scope: str, dev: bool = False) -> None:
    missing = missing_packages(scope, dev)
    if missing:
        subprocess.run(
            [
                "sudo",
                "apt-get",
                "install",
                "-y",
                "--no-install-recommends",
                *sorted(missing),
            ],
            check=True,
        )


def main() -> None:
    require_user()
    scope = select(sys.argv[1])
    install_dependencies(scope, dev=True)
    compilation_database(configure(scope, "test"))


if __name__ == "__main__":
    cli(main)
