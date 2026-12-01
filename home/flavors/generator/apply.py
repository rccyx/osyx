import os
import subprocess
import time
from fcntl import LOCK_EX, flock
from pathlib import Path
from shutil import which
from tempfile import NamedTemporaryFile

from .config import PALETTES_DIR, ROOT_DIR
from .reload import reload_desktop, signal_shells
from .render import ThemeError, generate_theme

CACHE = ROOT_DIR / ".cache"
ACTIVE = CACHE / "theme.current"
RELOAD = CACHE / "zsh-reload-trigger"


def apply_theme(mode: str) -> bool:
    palettes = sorted(
        path.stem for path in PALETTES_DIR.glob("*.toml") if path.is_file()
    )
    if not palettes:
        raise ThemeError(f"no palettes found in {PALETTES_DIR}")

    if not mode:
        mode = _choose(palettes)
        if not mode:
            return False

    CACHE.mkdir(parents=True, exist_ok=True)
    with (CACHE / "flavors.lock").open("a") as lock:
        flock(lock, LOCK_EX)
        theme = _next(palettes) if mode == "rotate" else mode
        if theme not in palettes:
            raise ThemeError(f"theme not found: {theme}")
        generate_theme(theme)
        _publish(ACTIVE, theme)
        _publish(RELOAD, str(time.time_ns()))
        signal_shells()
        reload_desktop(theme, ROOT_DIR)
    return True


def _next(palettes: list[str]) -> str:
    try:
        current = ACTIVE.read_text(encoding="utf-8").strip()
    except FileNotFoundError:
        return palettes[0]
    if current not in palettes:
        return palettes[0]
    return palettes[(palettes.index(current) + 1) % len(palettes)]


def _choose(palettes: list[str]) -> str:
    if not which("fzf"):
        raise ThemeError("fzf is required to choose a theme interactively")
    selected = subprocess.run(
        ["fzf", "--prompt=theme > ", "--height=40%"],
        input="\n".join(palettes) + "\n",
        stdout=subprocess.PIPE,
        text=True,
        check=False,
    )
    if selected.returncode in (1, 130):
        return ""
    try:
        selected.check_returncode()
    except subprocess.CalledProcessError as error:
        raise ThemeError(f"fzf exited with status {error.returncode}") from error
    return selected.stdout.strip()


def _publish(path: Path, value: str) -> None:
    with NamedTemporaryFile(
        mode="w", encoding="utf-8", dir=path.parent, delete_on_close=False
    ) as staged:
        staged.write(f"{value}\n")
        staged.flush()
        os.replace(staged.name, path)
