# OSYX workstation

## Bootstrap

Run from the repository root on Debian 13 amd64 as a regular user with sudo access. Start with Git and a working network connection.

```sh
./provisioning/bootstrap
```

The script verifies the mise release and installs it in `~/.local/bin`. It then runs `mise bootstrap --update` using [mise.toml](mise.toml). Mise installs Debian packages and shared tools, configures Docker's signed APT source, starts Docker and sets Zsh as your login shell. Log in again to use Zsh.

The [desktop task](desktop) verifies the GitHub release archives for GTK and OSYX fonts. Fonts go in `/usr/local/share/fonts/osyx` for all users. The task refreshes Fontconfig, copies missing files from [home](../home/) and generates Cinnabar on first setup. Existing home files are preserved. OSYX manages `~/.config/mise/conf.d/osyx.toml` for shared tools.

## Personal tools

```sh
./provisioning/bootstrap --personal
```

This also enables [pnpm and Bun](../home/.config/osyx/mise.toml). Edit `~/.config/osyx/mise.toml` for your own tools. Later runs preserve your file.

## Optional installs

Build Hyprland separately with [builders](../builders/README.md). The [system utilities](../system/), launcher, boot menu and dictation tools have their own installers.
