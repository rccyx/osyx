import os
import subprocess
import time
from fcntl import LOCK_EX, flock
from pathlib import Path
from tempfile import TemporaryDirectory
from typing import Optional

from .catalog import flavors, palette
from .config import CONFIG_DIR, ROOT_DIR, THEME_NAMES_FILE
from .hooks import run_hooks
from .palette import load_toml
from .reload import reload_desktop, signal_shells
from .render import ThemeError, generate_theme, write_output

CACHE = ROOT_DIR / ".cache"
RELOAD = CACHE / "zsh-reload-trigger"
PICKER_CANCELLED = 130


def apply_theme(mode: str) -> None:
    catalog = flavors()
    if not catalog:
        raise ThemeError("no bundled or user flavors found")

    rotate = mode == "rotate"
    if not mode:
        picked = _choose(catalog)
        if picked is None:
            return
        mode = picked

    CACHE.mkdir(parents=True, exist_ok=True)
    with (CACHE / "flavors.lock").open("a") as lock:
        flock(lock, LOCK_EX)
        theme = _next(sorted(catalog)) if rotate else mode
        if theme not in catalog:
            raise ThemeError(f"theme not found: {theme}")
        background = generate_theme(theme)
        write_output(RELOAD, f"{time.time_ns()}\n")
        signal_shells()
        reload_desktop(theme, background)
        run_hooks(theme, catalog[theme])


def _active() -> str:
    try:
        return str(load_toml(THEME_NAMES_FILE).get("flavor", ""))
    except FileNotFoundError:
        return ""


def _next(names: list[str]) -> str:
    current = _active()
    if current not in names:
        return names[0]
    return names[(names.index(current) + 1) % len(names)]


def _choose(catalog: dict[str, Path]) -> Optional[str]:
    # the native picker reads palettes and its selection from fixed HOME paths.
    with TemporaryDirectory(prefix="osyx-flavors-") as temporary:
        home = Path(temporary)
        directory = home / "flavors/palettes"
        directory.mkdir(parents=True)
        for name, folder in catalog.items():
            (directory / f"{name}.toml").symlink_to(palette(folder))
        write_output(home / ".cache/theme.current", f"{_active()}\n")
        return _pick(home)


def _pick(home: Path) -> Optional[str]:
    try:
        selected = subprocess.run(
            ["themes-pick"],
            env={**os.environ, "HOME": str(home), "XDG_CONFIG_HOME": str(CONFIG_DIR)},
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
