from pathlib import Path

from provisioning.engine import deb, portable
from provisioning.engine.release import ARCHITECTURE, Release

__all__ = ["install", "uninstall"]

DOWNLOADS = "https://github.com/obsidianmd/obsidian-releases/releases/download/v1.15.1"
# 1.15.1, 2026-11-12
AMD64 = deb.App(
    block="obsidian",
    packages=("obsidian",),
    releases=(
        Release(
            f"{DOWNLOADS}/obsidian_1.15.1_amd64.deb",
            "f77b6dfc8c040214f2febad2b1b9b051b6a838a47b0f4fb90a31cfcb79b8fcec",
        ),
    ),
)
# Obsidian has no .deb for arm64
ARM64 = portable.App(
    name="obsidian",
    release=Release(
        f"{DOWNLOADS}/obsidian-1.15.1-arm64.tar.gz",
        "acc219e57e2630c4936e7655126572b62167ea02c2e66f8c25c948ad072b4e70",
    ),
    launcher=Path(__file__).resolve().with_name("obsidian"),
)


def install() -> bool:
    if ARCHITECTURE == "arm64":
        return portable.install(ARM64)
    return deb.install(AMD64)


def uninstall() -> None:
    if ARCHITECTURE == "arm64":
        portable.uninstall(ARM64)
    else:
        deb.uninstall(AMD64)
