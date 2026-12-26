# Blocks

A block is a folder with two programs in it, `install` and `uninstall`. That's the whole system.

```text
terminal/kitty/
  install
  uninstall
  home/.config/kitty/kitty.conf
```

Everything a block needs sits in its folder: its config, its scripts, its package list, its versions. Delete the folder and it's gone. Copy the folder and you have your own.

## The command

```bash
blocks install terminal/kitty     # one block
blocks install terminal           # every block under terminal
blocks install runtimes editor    # a few folders
blocks uninstall terminal/kitty
```

`blocks` looks for folders with an `install` and runs them. It doesn't know what's inside, and it doesn't ask you to confirm. It stops at the first one that fails. With no folder it does nothing and tells you so.

You don't need it either. This is the same thing:

```bash
./terminal/kitty/install
```

`packages/blocks` in the repo is the command itself, about 60 lines of shell, and it installs the same way: `./packages/blocks/install`.

## How it thinks

- **Every man for himself.** Blocks don't check on each other. If a block needs another one, its `install` runs that one's `install`, like Hyprland does with gcc and Neovim does with Node.
- **Everything comes off.** Even `base/`. Some uninstalls leave shared packages behind, because other programs run on them, and the script says so at the top.
- **Twice is fine.** Install again and it says `already installed`. Uninstall something that isn't there and it says `not installed`.
- **Everything is pinned.** Downloads have a version and a checksum. Debian packages come from one day, written in the block, so you can move one block to a newer day and leave the rest. thyx and asryx are the exception. They're mine, so they install the newest commit.
- **Any language.** Simple blocks are shell. Use Python or a binary if you want, `blocks` only runs it.
- **Your config stays yours.** Install never writes over a file you already have. Uninstall does delete the program's config folder, so copy it first if you changed it. `~/.config/osyx` and your GPG keys never get deleted.

Two blocks can pin the same Debian package to different days, but your machine only has one of it, so they share whatever got installed. A later `apt upgrade` moves packages past their pin too.

## Order

Folders run by name. To change that, put a file called `order` in the parent folder, one name per line. Whatever isn't listed runs after, by name. Uninstall goes backwards.

## What OSyx comes with

These are in `provisioning/`, and the installer runs all of them. If something under `apps/` fails, you can skip it and the last screen shows the command to try again.

### base

| Block | What you get |
| --- | --- |
| `essentials` | sudo, Git, Python, curl, mise, uv, just. Uninstalling it removes sudo, so set a root password first |
| `system` | gnupg, locales, time zones and time sync, D-Bus, xdg tools, file, wget, rsync, lspci, lsusb, fingerprint login |
| `networking` | Wi-Fi, DNS, ssh, WireGuard, nftables, Bluetooth, USB mounting, ping, dig, traceroute |
| `audio` | PipeWire, WirePlumber, Bluetooth audio, media keys |
| `fonts` | our fonts release, emoji, Noto |
| `branding` | the OSyx name, version and logo |
| `build-tools` | gcc from Debian, clang, CMake, Ninja, Meson, shellcheck, bats |
| `home` | flavors in `~/flavors`, and `~/.config/osyx` |

### runtimes

| Block | What you get |
| --- | --- |
| `node` | Node |
| `rust` | Rust and Cargo |

### desktop

| Block | What you get |
| --- | --- |
| `gcc` | the gcc Hyprland needs, compiled from source |
| `hyprland` | Hyprland, hyprlock, hypridle, hyprpaper, hyprsunset, hyprshutdown, the portal, and the config in `~/.config/hypr` |
| `tools` | graphics drivers, portals, notifications, brightness, power, mpv, ffmpeg, clipboard |
| `screenshot` | `shot full` and `shot region` |
| `appearance` | the GTK theme, icons and cursor |
| `sddm` | the login screen |
| `thyx` | its theme, newest `dev` |
| `wallpaper` | swww |

### terminal

| Block | What you get |
| --- | --- |
| `git` | settings, short aliases, `gck`, `gll`, `gllc`, `sll`, `sllc`, `bllc` |
| `zsh` | zsh, Oh My Zsh, autosuggestions, highlighting. It becomes your login shell |
| `starship` | the prompt |
| `kitty` | the terminal |
| `tmux` | splits and sessions |
| `yazi` | file manager |
| `lsd` | `l` |
| `extract` | `extract file` opens zip, tar, 7z, rar, xz, zst and the rest |
| `tools` | fzf, ripgrep, fd, bat, jq, tree, man, direnv, strace, lsof, dua and a few more |

Git reads `~/.config/git/config` first and your own `~/.gitconfig` after it, so yours wins. Your name and email go in `~/.config/osyx/git/user.conf`.

### editor

| Block | What you get |
| --- | --- |
| `neovim` | Neovim, its config, and Node for the language servers |
| `codium` | VSCodium |

### builtins

`clock`, `launcher`, `plate`, `asryx` (speech to text, newest `main`) and `lookas` (audio visualizer).

### apps

`chromium`, ungoogled. Its flags are in `~/.config/chrome-flags.conf`, one per line.

## Examples

These come with OSyx in `~/.config/osyx/provisioning/blocks`, and nothing installs them for you. Use them, change them, delete them.

```bash
blocks install ~/.config/osyx/provisioning/blocks/tools/docker
```

| Folder | Blocks |
| --- | --- |
| `apps/` | `brave`, `localsend`, `obsidian` |
| `editor/` | `vscode` |
| `runtimes/` | `bun`, `go`, `pnpm` |
| `tools/` | `btop`, `docker`, `gh` |
| `aliases/` | see below |

| Aliases | Commands |
| --- | --- |
| `git` | `mpr`, `prs`, `issues`, `bws` (these need `gh`), `dlb` (force deletes every branch but the one you're on) |
| `clipboard` | `cop` copies the scrollback, `cpf` copies files, `ccmd` copies a command's output |
| `power` | `suspend`, `hibernate`, `reboot`, `sdn`, `logout` |
| `settings` | `kb` keyboard layout, `timezone`, `sync-time` |
| `tools` | `loc` (needs `pnpm`), `genpass_easy`, `genpass_mid`, `genpass_hard`, `vv`, `files`, `txkill`, `pp`, `man` with colors |

What's built in, what's an example and where to change each thing is in [customizing.md](customizing.md).

## Make your own

Say you want `gh`. Make the folder:

```bash
mkdir -p ~/.config/osyx/provisioning/blocks/tools/gh
cd ~/.config/osyx/provisioning/blocks/tools/gh
```

mise already knows how to download `gh`, so pin it in `mise.toml`:

```toml
[tools]
gh = "2.107.0" # 2026-12-10
```

Then `install`:

```sh
#!/bin/sh
# the folder's name is the tool and mise.toml pins it
set -eu
cd "$(dirname "$0")"
tool=$(basename "$PWD")
config=${XDG_CONFIG_HOME:-$HOME/.config}/mise/conf.d/osyx-$tool.toml

mise trust --quiet mise.toml
if cmp -s mise.toml "$config" && mise where "$tool" >/dev/null 2>&1; then
    echo "$tool already installed"
    exit 0
fi

mise install "$tool"
# mise only sees the tool everywhere once it's in the global config
mkdir -p "${config%/*}"
cp mise.toml "$config"
echo "$tool installed"
```

And `uninstall`:

```sh
#!/bin/sh
set -eu
cd "$(dirname "$0")"
tool=$(basename "$PWD")
config=${XDG_CONFIG_HOME:-$HOME/.config}/mise/conf.d/osyx-$tool.toml

if [ ! -f "$config" ]; then
    echo "$tool not installed"
    exit 0
fi

mise trust --quiet mise.toml
if mise where "$tool" >/dev/null 2>&1; then
    mise uninstall "$tool@$(mise current "$tool")"
fi
rm "$config"
echo "$tool uninstalled"
```

Make both executable and run it:

```bash
chmod +x install uninstall
blocks install .
```

If your program is a Debian package it's shorter, look at `tools/btop`. If it's a download with a checksum, look at `apps/localsend`.

## Testing

CI installs every built-in block, installs them all again, then uninstalls them twice, on x86 and ARM. gcc and Hyprland have their own job because they compile for hours. The examples get the same treatment one by one.
