#!/usr/bin/env bash
set -euo pipefail

test -f /.dockerenv
test "$(id -un)" = smoke
cd /workspace
export PATH="$HOME/.local/bin:$PATH"
export MISE_YES=1
export CI=true
export DEBIAN_FRONTEND=noninteractive
timeout 90 systemctl is-system-running --wait || test "$(systemctl is-system-running)" = degraded

# The desktop task copies only paths tracked by Git.
git init --quiet
git add --force home

original=$(sha256sum "$HOME/.bashrc")
personal="$HOME/.config/osyx/mise.toml"
config="$HOME/.config/mise/conf.d"

check_workstation() {
    # Check the packages, tools, repositories and services declared in mise.toml.
    mise -C provisioning bootstrap status --missing
    cmp home/flavors/generate.py "$HOME/flavors/generate.py"
    test -s "$HOME/.zshrc"
    systemctl is-enabled docker
    systemctl is-active docker
    sudo docker info >/dev/null
    test "$(getent passwd smoke | cut -d: -f7)" = /usr/bin/zsh
    test -s "$HOME/flavors/theme-names.toml"
    test -s "$HOME/.local/share/themes/Catppuccin-Dark-Macchiato-BL-LB/gtk-3.0/gtk.css"
    fc-list -f '%{file}\n' | grep '^/usr/share/fonts/osyx/' >/dev/null
    sed '/^\[bootstrap.packages\]/,$d' provisioning/mise.toml | cmp - "$config/osyx.toml"
    printf '%s\n' "$original" | sha256sum --check
}

./provisioning/bootstrap
check_workstation
test ! -e "$personal"
test ! -e "$config/personal.toml"

./provisioning/bootstrap --personal
cmp home/.config/osyx/mise.toml "$personal"
test "$config/personal.toml" -ef "$personal"
mise -C "$HOME" which pnpm
mise -C "$HOME" which bun

# Reapplying must preserve local edits.
echo '# local settings' >> "$personal"
echo '# local settings' >> "$HOME/.zshrc"
saved=$(sha256sum "$personal" "$HOME/.zshrc")
./provisioning/bootstrap --personal
check_workstation
printf '%s\n' "$saved" | sha256sum --check
