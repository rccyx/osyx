import os
import subprocess
import time
from fcntl import LOCK_EX, flock
from pathlib import Path
from tempfile import NamedTemporaryFile
from typing import Optional

from .config import PALETTES_DIR, ROOT_DIR, THEME_NAMES_FILE
from .palette import load_toml
from .reload import reload_desktop, signal_shells
from .render import ThemeError, generate_theme

CACHE = ROOT_DIR / ".cache"
RELOAD = CACHE / "zsh-reload-trigger"
PICKER_CANCELLED = 130


def apply_theme(mode: str) -> None:
    rotate = mode == "rotate"
    if not mode:
        picked = _choose()
        if picked is None:
            return
        mode = picked

    palettes = sorted(
        path.stem for path in PALETTES_DIR.glob("*.toml") if path.is_file()
    )
    if not palettes:
        raise ThemeError(f"no palettes found in {PALETTES_DIR}")

    CACHE.mkdir(parents=True, exist_ok=True)
    with (CACHE / "flavors.lock").open("a") as lock:
        flock(lock, LOCK_EX)
        theme = _next(palettes) if rotate else mode
        if theme not in palettes:
            raise ThemeError(f"theme not found: {theme}")
        generate_theme(theme)
        _publish(RELOAD, str(time.time_ns()))
        signal_shells()
        reload_desktop(theme, ROOT_DIR)


def _next(palettes: list[str]) -> str:
    try:
        current = str(load_toml(THEME_NAMES_FILE).get("flavor", ""))
    except FileNotFoundError:
        return palettes[0]
    if current not in palettes:
        return palettes[0]
    return palettes[(palettes.index(current) + 1) % len(palettes)]


def _choose() -> Optional[str]:
    try:
        selected = subprocess.run(
            ["themes-pick"],
            capture_output=True,
            text=True,
            check=False,
        )
    except FileNotFoundError as error:
        raise ThemeError("themes-pick is required to browse themes") from error

    if selected.returncode == PICKER_CANCELLED:
        return None
    try:
        selected.check_returncode()
    except subprocess.CalledProcessError as error:
        detail = selected.stderr.strip() or f"exit status {error.returncode}"
        raise ThemeError(f"themes-pick: {detail}") from error
    return selected.stdout.removesuffix("\n")


def _publish(path: Path, value: str) -> None:
    with NamedTemporaryFile(
        mode="w", encoding="utf-8", dir=path.parent, delete_on_close=False
    ) as staged:
        staged.write(f"{value}\n")
        staged.flush()
        os.replace(staged.name, path)
