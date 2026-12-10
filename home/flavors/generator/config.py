from __future__ import annotations

from pathlib import Path

SCRIPT_DIR = Path(__file__).resolve().parents[1]
ROOT_DIR = SCRIPT_DIR.parent
FLAVORS_DIR = ROOT_DIR / "flavors"
TEMPLATES_DIR = FLAVORS_DIR / "templates"
BACKGROUNDS_DIR = FLAVORS_DIR / "backgrounds"
PALETTES_DIR = FLAVORS_DIR / "palettes"
THEME_NAMES_FILE = FLAVORS_DIR / "theme-names.toml"

OUTPUTS = {
    "mako.conf.j2": ".config/mako/config",
    "yazi.toml.j2": ".config/yazi/theme.toml",
    "starship.toml.j2": ".config/starship.toml",
    "dircolors.j2": ".dircolors",
    "hypr.lua.j2": ".config/hypr/theme.lua",
    "tmux.conf.j2": ".tmux.conf",
    "launcher.toml.j2": ".config/osyx/launcher/theme.toml",
    "powyx.toml.j2": ".config/osyx/powyx/theme.toml",
    "clock.theme.j2": ".config/osyx/clock/theme.toml",
    "ctrlyx.toml.j2": ".config/osyx/ctrlyx/theme.toml",
    "lookas.toml.j2": ".config/lookas.toml",
    "tui.toml.j2": ".config/osyx/tui/theme.toml",
    "bootyx.toml.j2": ".config/osyx/bootyx/theme.toml",
    "gitconfig.j2": ".gitconfig.d/theme",
}
