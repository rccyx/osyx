from pathlib import Path

from provisioning.engine import portable
from provisioning.engine.release import Release, either

__all__ = ["install", "uninstall"]

DOWNLOADS = (
    "https://github.com/ungoogled-software/ungoogled-chromium-portablelinux/"
    "releases/download/159.0.8154.112-1"
)
APP = portable.App(
    name="chromium",
    # ungoogled-chromium 159.0.8154.112-1, 2026-12-18
    release=either(
        amd64=Release(
            f"{DOWNLOADS}/ungoogled-chromium-159.0.8154.112-1-x86_64_linux.tar.xz",
            "d80a20197637712e6d93d28803e7dc24fff72e567571284d6c6c5a5f3bceff1c",
        ),
        arm64=Release(
            f"{DOWNLOADS}/ungoogled-chromium-159.0.8154.112-1-arm64_linux.tar.xz",
            "e9f0e5a44392b911ab0a09c5d495cc36f937665fc0351cfdb438ed379b609b6c",
        ),
    ),
    launcher=Path(__file__).resolve().with_name("chromium"),
)


def install() -> bool:
    return portable.install(APP)


def uninstall() -> None:
    portable.uninstall(APP)
