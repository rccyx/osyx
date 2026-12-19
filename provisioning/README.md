# Provisioning

Turns a stock Debian 13 install into OSyx, and turns it back.

No ISO, no custom installer, no fork of Debian. You install plain Debian Trixie, clone this repo, run one script, and the machine becomes OSyx. Run one command and it's plain Debian again.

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

Bootstrap does three things:

1. Installs `osyx-essentials` (sudo, git, python3, curl, ca-certificates) through apt.
2. Downloads mise into `~/.local/bin`, checked against a pinned SHA-256, and installs uv and just with it.
3. Runs `just install` in `provisioning/`, which installs every block in order.

Want pnpm, Bun and your own tools on top? Pass `--personal`.

```sh
./provisioning/bootstrap --personal
```

Your tools live in `~/.config/osyx/mise.toml`. It's copied once and never overwritten, so edit it freely.

## Commands

Everything runs from `provisioning/`.

```sh
just install                 # every block
just install fonts branding  # only these
just uninstall audio         # take one block off
just uninstall               # everything, in reverse order
```

`just i` and `just u` are the short forms.

What happens if you run `just install` 50 times? Nothing. Every block checks what's already on the machine first. If it's all there, the block prints `already installed` and moves on. No sudo prompt, no apt, no file gets rewritten.

Same goes for uninstall. A block that was never installed prints `not installed` and does nothing.

## Blocks

Each folder here is one block. The folders are just how the code is organised, you never `cd` into them.

| Block | What it puts on the machine |
| --- | --- |
| essentials | sudo, git, python3, curl, ca-certificates, uv, just, and mise itself |
| system | locales, time sync, D-Bus user session, archive tools, rsync, wget |
| networking | iwd, systemd-resolved, WireGuard, nftables, Bluetooth, SSH client |
| audio | PipeWire, WirePlumber, Bluetooth audio, playerctl |
| desktop | Xwayland, portals, Mesa, mako, grim and slurp, mpv, Nautilus, wl-clipboard |
| terminal | kitty, tmux, Neovim, fzf, ripgrep, fd, bat, btop, yazi, lsd, dua |
| shell | Zsh as your login shell, Starship, Oh My Zsh and its plugins |
| development | GCC, CMake, Ninja, Meson, Clang, shellcheck, strace, Node, Rust, Go, gh |
| docker | Docker Engine, its signed apt source, and the running service |
| login | SDDM and fprintd for fingerprint login |
| wallpaper | swww, built from source with its build headers |
| fonts | the OSyx fonts in `/usr/share/fonts/osyx` |
| appearance | the Catppuccin GTK theme |
| home | your dotfiles from [home](../home/), and the first Flavors theme |
| branding | the OSyx name and logo, system wide |

A block is a folder with up to three things in it:

| File | What it holds | Who installs it |
| --- | --- | --- |
| `packages` | Debian packages, one per line with a comment saying why | apt, through the `osyx-<block>` metapackage |
| `mise.toml` | runtimes and tools at pinned versions, plus Docker's apt source, the login shell and the Oh My Zsh repos | mise |
| `__init__.py` | what's neither of those: fonts, branding, the GTK theme, your home files | Python |

Don't like a package? Delete its line from `packages` and run `just install` again. apt removes it.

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

> [!NOTE]
> Docker's packages stay in mise. They come from Docker's own apt repository, so they can't be in a metapackage until that repository is set up, and mise sets it up.

## Uninstall

Debian packages come off through apt, as above. Everything else gets a receipt.

Every block writes a receipt to `/var/lib/osyx/<block>/receipt.json` before it touches anything. The receipt lists only what that block added:

- Docker's packages, if they weren't installed before
- tools, repositories, apt sources and services it set up
- your previous login shell
- every file it wrote, and every file it backed up

Uninstall reads the receipt and reverses exactly that. Nothing else.

Say docker pulled in `containerd.io`. It's in the docker receipt, so `just uninstall docker` removes it.

Home files you edited after they were copied stay. They're yours now.

> [!NOTE]
> mise is removed on a full uninstall only if bootstrap is the one that downloaded it. `osyx-essentials` goes last, so python3 and curl leave only if nothing else on the machine needs them.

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

`just install branding` gives the machine the OSyx name and logo. `just uninstall branding` gives Debian back.

| File | What changes |
| --- | --- |
| `/usr/lib/os-release` | `NAME="OSyx"`, `ID=osyx`, `ID_LIKE=debian`, version and codename from [brand](../brand/) |
| `/etc/issue`, `/etc/issue.net` | the TTY and SSH login banner |
| `/etc/motd` | `Debian GNU/Linux` becomes `OSyx` |
| `/usr/share/icons/hicolor/*/apps/osyx.*` | the logo, which `LOGO=osyx` in os-release points to |

The version and codename come from `brand/VERSION` and `brand/CODENAME`. Edit them by hand and run `just install branding` again.

os-release and the issue files belong to Debian's `base-files` package. A Debian point release would quietly put Debian's back. So branding moves Debian's copies aside with `dpkg-divert` (they sit next to ours as `.distrib`), and dpkg writes any future update there instead. Uninstall moves them back.

Anything that reads os-release picks up the new name. `macchina`, `fastfetch`, `hostnamectl`, your prompt. The distro line says `OSyx 0.1.0 (Melville)`.

`ID_LIKE=debian` is there so tools that check for Debian keep working. `/etc/debian_version` and `DEBIAN_CODENAME=trixie` still say what the base is.

> [!TIP]
> Fetch tools draw their own ASCII logo, picked from `ID` and then `ID_LIKE`. None of them ship an OSyx one, so expect Debian's swirl or a generic logo until you point the tool at your own art in its config.

## CI

Every change runs the full lifecycle in a clean Debian Trixie container:

1. Snapshots the clean host: packages, login shell, home files, apt sources, enabled services, branding files, fonts and icons.
2. Runs bootstrap and checks everything got installed.
3. Runs bootstrap again and fails if a single command ran or a single file got written.
4. Runs `--personal` twice and checks your edits survive.
5. Uninstalls branding alone, checks Debian is back, reinstalls it.
6. Uninstalls everything and diffs the host against the first snapshot.

If uninstall leaves one file behind, CI fails. See [provisioning-test.sh](../.github/scripts/provisioning-test.sh).

## Optional installs

Build Hyprland separately with [builders](../builders/README.md). The [system utilities](../system/), launcher, boot menu and dictation tools have their own installers.

[candidates.txt](candidates.txt) lists tools under consideration.
