# Your OSyx settings

This folder lives in `~/.config/osyx/` on your machine. It's yours. OSyx copies it once and never overwrites it, and everything here loads after the shared settings, so your version wins.

**Change this first:** your name and email in `git/user.conf`. They go on every commit you make. The same file shows how to sign commits with SSH or GPG.

| File | What it's for |
| --- | --- |
| `git/user.conf` | your name, email and commit signing |
| `git/aliases.conf` | Git shortcuts |
| `hypr/keybinds.lua` | your own shortcuts, and F1 to F7 for sound and brightness |
| `hypr/input.lua` | your keyboard, mouse and touchpad |
| `hypr/startup.lua` | the apps that open when you log in, and where |
| `launcher/config.toml` | the apps in the launcher |
| `ctrlyx/config.toml` | the control center |
| `zsh/env.zsh` | your tool paths |
| `zsh/aliases.zsh` | your shell shortcuts |
| `flavors/` | your own themes and wallpapers |

F1 mutes, F2 and F3 change the volume, F6 and F7 the brightness. Programs don't see those keys anymore. Want them back? Delete the lines in `hypr/keybinds.lua`.

OSyx supports US QWERTY and French AZERTY. It starts with the one you picked in the installer, and Super + Space switches to the other.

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
