# Theming

One key press changes the look of the entire OSyx desktop. Window borders, notifications, the shell prompt, the status line, the launcher, the clock, the wallpaper, the login screen, the boot screen and even the 3D logo all follow the active theme.

I call a complete desktop theme a **flavor**. Each flavor is a folder containing its colors, wallpaper and optional shader and login configuration. Removing the folder removes the flavor.

- [Switching](#switching)
- [Where everything is](#where-everything-is)
- [Inside a flavor](#inside-a-flavor)
- [Making one](#making-one)
- [The colors](#the-colors)
- [The logo texture](#the-logo-texture)
- [The login screen](#the-login-screen)
- [Hooks](#hooks)
- [Adding and removing](#adding-and-removing)

## Switching

```bash
themes            # Open the TUI picker and fuzzy search for a flavor
themes cinnabar   # Apply Cinnabar directly
themes rotate     # Apply the next flavor alphabetically
```

Press `Alt + R` to rotate flavors. This shortcut is configured out of the box.

## Where everything is

```text
~/flavors/themes/            Flavors shipped with OSyx
~/.config/osyx/theming/
  flavors/                   Personal flavors
  hooks/                     Scripts for other applications
```

A fresh installation starts with Cinnabar.

Personal flavors take precedence over shipped flavors with the same name. To modify a shipped flavor, copy its folder into `~/.config/osyx/theming/flavors/` and edit the copy. OSyx uses your version while leaving the original untouched.

## Inside a flavor

The folder name is the flavor name. There is no ID, manifest or registration list.

```text
egypt/
  desktop.toml      Desktop colors
  background.jpg    Wallpaper
  texture.glsl      3D logo material
  login.conf        Login screen configuration
```

Only `desktop.toml` is required. The other files have defaults:

| Missing file | Result |
| --- | --- |
| `desktop.toml` | OSyx ignores the folder |
| `background.*` | The current wallpaper stays in place |
| `texture.glsl` | The logo uses Cinnabar's texture |
| `login.conf` | Shipped flavors use their supplied login preset. Other flavors use Cinder, the preset with the video background |

Wallpapers support `jpg`, `jpeg`, `png` and `webp`.

## Making one

Start with a flavor you already like:

```bash
cp -r ~/flavors/themes/cinnabar ~/.config/osyx/theming/flavors/lava
themes lava
```

This creates a flavor named `lava` with the same appearance as Cinnabar. Replace its wallpaper and edit the colors in `desktop.toml`, then run `themes lava` again to apply your changes.

## The colors

`desktop.toml` contains 83 colors, grouped by the application that uses them. Each value is a six digit hexadecimal color. The leading `#` is optional.

```toml
[plate]
foreground = "f0eddf"
accent = "c2b590"
muted = "bdb9a7"
body = "a69b79"
shade = "343322"
```

| Section | What it colors |
| --- | --- |
| `starship` | The shell prompt and `git log` |
| `tmux` | The status line, pane borders, messages and notification borders |
| `hyprland` | Window borders |
| `mako` | Notifications and the Yazi file manager |
| `kitty` | The launcher's background and low priority notifications |
| `dircolors` | File names in `ls` |
| `tui` | Terminal applications and the launcher's text |
| `powyx` | The power menu |
| `clock` | The clock, timer and stopwatch |
| `ctrlyx` | The control center's gauges |
| `lookas` | The audio visualizer |
| `bootscreen` | The boot screen |
| `plate` | The machine card beside the 3D logo |

> [!NOTE]
> Kitty's 16 terminal colors are configured in `~/.config/kitty/kitty.conf` and remain the same across every flavor.

If an application requests a color that isn't defined, the flavor switch fails with an error naming the missing color. OSyx validates the colors before changing the desktop, so a typo can't leave different parts of the desktop using different flavors.

## The logo texture

The `[plate]` section controls the 3D OSyx logo. Its `texture.glsl` file defines the logo's material. Malachite uses banded stone, Bronzite uses polished metal and Egypt has its own carved gold.

The texture is written in GLSL, the language used by graphics cards. This is the complete shader for Bronzite:

```glsl
const Finish FINISH = Finish(0.0, 0.0, 1.0, 0.0, 0.16);

vec3 surface(vec2 p)
{
    return vec3(0.0, 1.0, 1.0);
}
```

`FINISH` describes the material:

| Order | Value | Effect |
| --- | --- | --- |
| 1 | `relief` | Carving depth |
| 2 | `rough` | Reflection blur |
| 3 | `gloss` | Reflection strength |
| 4 | `sheen` | Soft light along the edges, similar to velvet |
| 5 | `diffuse` | Amount of plain light reflected |

`surface` runs for every point on the logo and returns its height, gloss and tone. The tone controls how the flavor's color appears at that point. Values below `1.0` darken the color, while values above `1.0` lighten it.

The logo occupies roughly `4` to `6` on both axes, with its center at `x = 5.08`.

Several helper functions are available for building textures:

| Helper | Result |
| --- | --- |
| `hash(p)` | A consistent random number for a point |
| `noise(p)` | Smooth random hills |
| `clouds(p)` | Layered noise for stone and smoke |
| `stir(p, amount)` | Distorts a point, useful for marble |
| `cells(p)` | Distances to the two nearest cells, useful for cracks and scales |

By default, the logo uses `shade`, `body` and `accent` from `[plate]`. A texture can also supply its own colors. Set `paint` inside `surface` to apply a color:

```glsl
paint = vec4(0.36, 0.81, 0.98, 1.0);
```

The first three values are red, green and blue. The last value controls how much of the paint covers the metal.

> [!TIP]
> Plate checks the active flavor's texture once per second. Keep Plate open beside your editor to see changes after each save. If the shader fails to compile, Plate keeps the last working version and prints the file and line number when it closes.

## The login screen

The login screen has its own configuration because it has its own design. Desktop colors don't affect it. A flavor can have a bright desktop and a black login screen with the form on the left.

`login.conf` is a [thyx](https://github.com/rccyx/thyx) preset. Thyx documents all available options.

When a flavor has a wallpaper, the login screen uses the same image. To use a video, put `background.mp4` in the flavor folder as well. The login screen plays the video while the desktop continues to use the image.

Preview the login screen without logging out:

```bash
thyx preview
```

This opens the login screen in a window.

## Hooks

OSyx themes the desktop. Editors, browsers and other applications can have their own theme settings, so OSyx provides hooks for configuring them.

Every executable file in `~/.config/osyx/theming/hooks/` runs after a flavor has been applied. OSyx passes two arguments to each hook:

| Argument | Value |
| --- | --- |
| `$1` | The flavor name, such as `cinnabar` |
| `$2` | The path to the flavor folder |

A hook can be a shell script, a Python script or a compiled binary. OSyx executes it after applying the flavor.

### The hooks included with OSyx

**`vscode`** keeps VSCodium and VS Code on Atom One Dark across flavor changes. If someone selects another theme inside the editor, the next flavor change restores Atom One Dark. Edit one line in the hook to use a different theme.

**`nvim`** selects a Neovim colorscheme for each flavor:

```sh
case $1 in
    cinnabar | sienna | vermilion) theme=ashen ;;
    amber | gilded) theme=gruvbox ;;
    malachite) theme=terafox ;;
    *) theme=vague ;;
esac
```

The hook writes the selected name to `~/.local/state/osyx/nvim/theme`. The Neovim configuration shipped with OSyx watches this file, so open Neovim instances change colorscheme when the desktop changes, even during an active editing session.

Users with their own Neovim configuration can read the same file. They can also remove the hook and manage their colorscheme themselves.

### Hooking up another application

An editor based on VS Code can use the same settings format. This hook selects a theme based on the active flavor:

```sh
#!/bin/sh

case $1 in
    kyanite | larimar) theme="Tokyo Night" ;;
    *) theme="Atom One Dark" ;;
esac

sed -i "s/\"workbench.colorTheme\": *\"[^\"]*\"/\"workbench.colorTheme\": \"$theme\"/" \
    ~/.config/VScodeBasedEditor/User/settings.json
```

Save it as `~/.config/osyx/theming/hooks/VScodeBasedEditor` and make it executable:

```bash
chmod +x ~/.config/osyx/theming/hooks/VScodeBasedEditor
```

The hook runs during the next flavor change. The selected themes must already be installed in the application. A hook only selects a theme that the application provides.

Some applications accept individual colors instead of a theme name. The hook receives the flavor folder as `$2`, so it can read `desktop.toml` directly.

For example, this Python hook writes the flavor's TUI accent color to a Rofi stylesheet:

```python
#!/usr/bin/env python3

import sys
import tomllib
from pathlib import Path

colors = tomllib.loads((Path(sys.argv[2]) / "desktop.toml").read_text())
accent = colors["tui"]["accent"].lstrip("#")

rofi = Path.home() / ".config/rofi/colors.rasi"
rofi.parent.mkdir(parents=True, exist_ok=True)
rofi.write_text(f"* {{ accent: #{accent}; }}\n")
```

### When a hook fails

OSyx finishes applying the desktop flavor before starting any hooks. A hook failure therefore can't leave the desktop partially themed.

Hooks run sequentially in alphabetical order. Each hook gets a five second timeout. If a hook fails or times out, OSyx prints a warning containing its name and continues with the remaining hooks.

To disable a hook, delete its file or remove its executable permission:

```bash
chmod -x ~/.config/osyx/theming/hooks/vscode
```

## Adding and removing

Each flavor is a single folder, so a shared flavor can live in its own GitHub repository. The flavor files belong at the repository's top level.

Install a flavor with:

```bash
themes add someone/egypt
```

OSyx downloads the repository, validates its contents and applies the flavor. The repository name becomes the flavor name.

GitHub is the default host. Other Git hosts work when you provide their address:

```bash
themes add gitlab.com/someone/egypt
themes add git@git.example.com:someone/egypt.git
```

OSyx copies only the files described in [Inside a flavor](#inside-a-flavor), along with `background.mp4` when the repository contains a login video. Everything else in the repository is discarded.

Every value in `desktop.toml` must be a plain color because OSyx writes those values into application configuration files. If validation fails, OSyx reports the reason and installs nothing.

Remove a personal flavor with:

```bash
themes remove egypt
```

This permanently deletes its folder from `~/.config/osyx/theming/flavors/`. If the removed flavor is currently active, OSyx switches to the next available flavor.

Shipped flavors under `~/flavors/themes/` remain untouched.

> [!IMPORTANT]
> OSyx never executes scripts from a flavor folder. Hooks only run from `~/.config/osyx/theming/hooks/`, and users must place files in that folder themselves.

A shared flavor should contain desktop appearance settings. It shouldn't choose an editor theme because its author can't know which editors or themes are installed on another machine.