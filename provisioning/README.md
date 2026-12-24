# Provisioning

Turns a bare Debian 13 install into OSyx.

No ISO, no custom installer, no fork of Debian. You install plain Debian Trixie, clone this repo, run one script, and the machine becomes OSyx.

## Install

All you need is a fresh Debian 13 install with git and sudo. Bootstrap installs everything else, curl and python3 included.

```sh
git clone https://github.com/rccyx/osyx && ./osyx/provisioning/bootstrap
```

Run it as your normal user. It asks for sudo when it needs it.

<details>
<summary>Bare Debian without git or sudo</summary>

A minimal Debian install (no desktop picked in the installer) has neither. Log in as root once:

```sh
su -
apt update && apt install -y git sudo
usermod -aG sudo yourname
exit
```

Log out and back in so the sudo group applies, then run the clone command above.

</details>

That's it. Log out and back in for Zsh, then reboot.

Bootstrap takes every Debian package from one fixed day, the `debian` date at the top of the script. When it's done, apt goes back to normal Debian updates. `just install` always uses normal Debian.

It does three things:

1. Installs `osyx-essentials` (sudo, git, python3, curl, ca-certificates) through apt.
2. Downloads mise into `~/.local/bin`, checked against a pinned SHA-256, and installs uv and just with it.
3. Runs `just install` in `provisioning/`, which installs every block in order.

Your own setup lives in `~/.config/osyx`. It's copied once and never overwritten, so edit it freely. Start with your name and email in `~/.config/osyx/git/user.conf`.

## Commands

Everything runs from `provisioning/`.

```sh
just install                 # every block
just install fonts branding  # only these
just install --without gcc   # everything but these
just uninstall audio docker  # take optional blocks off
```

`just i` and `just u` are the short forms.

What happens if you run `just install` 50 times? Nothing. Every block checks what's already on the machine first. If it's all there, the block prints `already installed` and moves on. No sudo prompt, no apt, no file gets rewritten.

Same goes for uninstall. A block that was never installed prints `not installed` and does nothing.

## Blocks

Each block is one folder. `core/` is OSyx itself, my own tools included. `apps/` is other people's apps, and `engine/` is the code that installs all of it. To add a block, add its folder and one line in `blocks.py`.

| Block | What it puts on the machine |
| --- | --- |
| essentials | sudo, git, python3, curl, ca-certificates, uv, just, and mise itself |
| system | locales, time sync, D-Bus user session, archive tools, rsync, wget, fprintd |
| networking | iwd, systemd-resolved, WireGuard, nftables, Bluetooth, SSH client |
| audio | PipeWire, WirePlumber, Bluetooth audio, playerctl |
| desktop | Xwayland, portals, Mesa, mako, grim and slurp, mpv, Nautilus, wl-clipboard |
| terminal | kitty, tmux, Neovim, fzf, ripgrep, fd, bat, btop, yazi, lsd, dua |
| shell | Zsh as your login shell, Starship, Oh My Zsh and its plugins |
| development | GCC, CMake, Ninja, Meson, Clang, shellcheck, strace, Node, pnpm, Bun, Rust, Go, gh |
| docker | Docker Engine, Compose and Buildx from Docker's own releases at pinned versions, and the running service |
| login | SDDM |
| wallpaper | swww, built from source with its build headers |
| lookas | My audio visualizer, built from source |
| fonts | the OSyx fonts in `/usr/share/fonts/osyx` |
| appearance | the Catppuccin GTK theme |
| home | your dotfiles from [home](../home/), and the first Flavors theme |
| branding | the OSyx name and logo, system wide |
| gcc | GCC, compiled from source by the [builders](../builders/) |
| hyprland | Hyprland and its tools, compiled with that GCC |
| asryx | [ASRYX](https://github.com/rccyx/asryx), speech to text, pinned to v2.0.1 |
| thyx | [THYX](https://github.com/rccyx/thyx), the login theme, from its `dev` branch |
| brave | Brave, its official release at a pinned version |
| chromium | [ungoogled-chromium](https://github.com/ungoogled-software/ungoogled-chromium), Chromium without Google's services, at a pinned version |
| vscode | VS Code, its official release at a pinned version |
| obsidian | Obsidian, its official release at a pinned version |
| localsend | [LocalSend](https://localsend.org), sends files to phones and computers on the same Wi-Fi |

The last five are extras. If one fails, everything else still installs, and `just install brave vscode` tries them again.

A block is a folder with up to three things in it:

| File | What it holds | Who installs it |
| --- | --- | --- |
| `packages` | Debian packages, one per line with a comment saying why | apt, through the `osyx-<block>` metapackage |
| `mise.toml` | runtimes and tools at pinned versions, plus the login shell and the Oh My Zsh repos | mise |
| `__init__.py` | what's neither of those: fonts, branding, the GTK theme, your home files | Python |

Don't like a package? Delete its line from `packages` and run `just install` again. apt removes it.

Most blocks are the OS itself and stay. These come off, for when you'd rather bring your own: audio, terminal, development, docker, login, wallpaper, lookas, gcc, hyprland, asryx, thyx and every app. Hyprland has to go before GCC.

## Metapackages

Every block's `packages` file becomes one Debian package, `osyx-audio`, `osyx-desktop` and so on. It has no files in it, only a list of what it depends on. Kali does the exact same thing (`kali-linux-default`, `kali-desktop-xfce`), so does Ubuntu (`ubuntu-desktop`) and Mint (`mint-meta-cinnamon`).

`just install audio` builds `osyx-audio.deb` on the spot with `dpkg-deb` and hands it to apt. apt installs the 8 audio packages and marks them as "installed because osyx-audio needs them".

`just uninstall audio` purges `osyx-audio`, and `apt autoremove` takes out everything nothing else needs anymore.

apt does the bookkeeping, so these just work:

- You had `curl` before OSyx. apt marked it as installed by you, so it stays forever.
- You run `apt install ripgrep` yourself later. Same thing, it stays when the terminal block goes.
- Audio and desktop both need `wireplumber`. Removing audio leaves it alone.
- You delete a line from `packages`. That package is an orphan on the next `just install`, and autoremove cleans it up.

The version is `brand/VERSION` plus a short hash of the list, like `0.1.0+3f9a2c1d`. Same list, same version, and apt has nothing to do. That's how a second `just install` knows it's done.

There's no umbrella `osyx` package on top. Ubuntu has one (`ubuntu-desktop`), and that's why removing a single app there tells you it'll remove `ubuntu-desktop` too.

See what's on the machine right now:

```sh
dpkg -l 'osyx-*'
```

## Uninstall

Only the optional blocks come off. Ask for anything else and it refuses, the rest is OSyx.

```sh
just uninstall docker
```

Debian packages come off through apt, as above. For the rest, every block writes a receipt to `/var/lib/osyx/<block>/receipt.json` before it touches anything. It lists only what that block added:

- tools, repositories, apt sources and services it set up
- the folders a tool made in your home, like `~/.cargo` for Rust or `~/.config/go` for Go

Uninstall reads the receipt and reverses exactly that. `just install docker` puts it all back.

Your home files never come off. They're copied once, never overwritten, and yours to change.

<details>
<summary>Why mise, if it can't uninstall anything</summary>

mise installs. It reads a block's `mise.toml` and makes the machine match it: apt packages, apt sources with pinned key fingerprints, tools at exact versions with checksums in `mise.lock`, git repos at exact commits, services, the login shell. Writing all of that by hand would be a few hundred lines of shell per block.

What mise doesn't do is remove apt packages, apt sources, services or repos. `mise bootstrap unapply` only removes files it linked.

So Debian packages went to apt, which can remove them, and mise keeps the runtimes and tools, which `mise uninstall` removes. For the rest mise sets up, our Python remembers what was missing before mise ran and reverses it. That's the receipt.

</details>

<details>
<summary>Why not Terraform or Ansible</summary>

Terraform has the right idea: declare state, keep a state file, `plan`, `apply`, `destroy`. But it's built for cloud APIs. There's no solid provider for apt on a local machine, so every resource turns into shell inside HCL with a hand written destroy step. And its state file would sit next to dpkg's own database, which already is a state file for the machine.

Ansible's `state: absent` removes only what you list. It doesn't remember what it added, so the full reverse is still on you.

</details>

## Branding

`just install branding` gives the machine the OSyx name and logo.

| File | What changes |
| --- | --- |
| `/usr/lib/os-release` | `NAME="OSyx"`, `ID=osyx`, `ID_LIKE=debian`, version and codename from [brand](../brand/) |
| `/etc/issue`, `/etc/issue.net` | the TTY and SSH login banner |
| `/etc/motd` | `Debian GNU/Linux` becomes `OSyx` |
| `/usr/share/icons/hicolor/*/apps/osyx.*` | the logo, which `LOGO=osyx` in os-release points to |

The version and codename come from `brand/VERSION` and `brand/CODENAME`. Edit them by hand and run `just install branding` again.

os-release and the issue files belong to Debian's `base-files` package. A Debian point release would quietly put Debian's back. So branding moves Debian's copies aside with `dpkg-divert` (they sit next to ours as `.distrib`), and dpkg writes any future update there instead.

Anything that reads os-release picks up the new name. `macchina`, `fastfetch`, `hostnamectl`, your prompt. The distro line says `OSyx 0.1.0 (Melville)`.

`ID_LIKE=debian` is there so tools that check for Debian keep working. `/etc/debian_version` and `DEBIAN_CODENAME=trixie` still say what the base is.

> [!TIP]
> Fetch tools draw their own ASCII logo, picked from `ID` and then `ID_LIKE`. None of them ship an OSyx one, so expect Debian's swirl or a generic logo until you point the tool at your own art in its config.

## CI

Every change runs the full lifecycle in a clean Debian Trixie container:

1. Runs bootstrap and checks everything got installed.
2. Runs bootstrap again and fails if a single command ran or a single file got written.
3. Edits your files, runs bootstrap again and checks your edits survive.
4. Checks that core blocks refuse to uninstall.
5. Takes every optional block off and checks everything its receipt lists is gone: its metapackage, mise tools, apt sources, services, repositories and the folders its tools made in your home. Then it puts the block back and checks the whole workstation again.

If an optional block leaves anything it added behind, CI fails and names it. See [provisioning-test.sh](../.github/scripts/provisioning-test.sh).

## Optional installs

Build Hyprland separately with [builders](../builders/README.md). The [system utilities](../system/), launcher, boot menu and dictation tools have their own installers.

[candidates.txt](candidates.txt) lists tools under consideration.
