# OSYX configuration

This directory installs as `~/.config/osyx/`. My workstation settings live
in `hypr/`, `zsh/`, `git/`, `flavors/`, `launcher/`, and `ctrlyx/`.

Zsh reads `zsh/env.zsh` during environment setup and the remaining
`zsh/*.zsh` files, including aliases, at the end of startup. Hyprland
loads the matching files in `hypr/` after its shared input, keybind,
and startup modules. Git includes `git/user.conf` for identity and
signing, and `git/aliases.conf` for aliases.

Use `~/.config/osyx/zsh/env.zsh` for your own tool paths and initialization.
My file loads Conda and Nix from local installations.
Adjust those paths for your machine and keep the blocks you use.

## Personal commands

I keep hardware-specific scripts in `~/.config/osyx/bin/`, which Zsh adds to PATH.
My Alt+V binding in `hypr/keybinds.lua` runs `bin/vocaster` to toggle the
Focusrite Vocaster One input through ALSA. It also accepts `mute`, `unmute`
and `state`. Remove that binding or point it at your own device script
if you use different hardware.

## Flavors

Put a TOML palette in `flavors/palettes/` and a wallpaper with the same
basename in `flavors/backgrounds/`. See Sakura and Onyx in those directories.
A user palette or wallpaper with the same name as a bundled file takes
precedence. The picker and Alt+R rotation include both sets of flavors.

```sh
python3 ~/flavors/generate.py apply sakura
```

Set Neovim colorschemes in `~/.config/nvim/flavors.toml` under
`[colorschemes]`. Flavors records the selected scheme as `nvim` in the
`[apps]` table of `~/flavors/theme-names.toml`. The shipped Neovim config
watches that file. A custom config can read the same value and apply its
own scheme. A flavor without a mapping leaves the editor's theme alone.
