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

# The home block copies only paths tracked by Git.
git init --quiet
git add --force home

personal="$HOME/.config/osyx/mise.toml"
config="$HOME/.config/mise/conf.d"
blocks=$(find provisioning -mindepth 1 -maxdepth 1 -type d ! -name '.*' ! -name __pycache__ | wc -l)

osyx() {
    (cd provisioning && mise -C essentials exec -- just "$@")
}

installed() {
    dpkg-query -W -f '${db:Status-Abbrev}' "$1" 2>/dev/null | grep -q '^ii'
}

# One kind of entry from a receipt, which root owns.
owned() {
    python3 -c 'import json, sys; print(*json.loads(sys.argv[1]).get(sys.argv[2], []), sep="\n")' "$1" "$2"
}

# Everything the block's receipt says it added is gone after uninstall.
check_removed() {
    local block=$1 receipt=$2 entry
    left() {
        echo "uninstall $block left $1 behind" >&2
        return 1
    }
    if [[ -e /var/lib/osyx/$block ]]; then left "its receipt"; fi
    if [[ -f provisioning/$block/packages ]] && installed "osyx-$block"; then left "osyx-$block"; fi
    if [[ -f provisioning/$block/mise.toml ]] && mise -C "provisioning/$block" bootstrap status --missing; then
        left "its mise tools"
    fi
    while read -r entry; do
        if [[ -n $entry ]] && installed "$entry"; then left "$entry"; fi
    done <<< "$(owned "$receipt" packages)"
    while read -r entry; do
        if [[ -n $entry ]] && systemctl is-enabled --quiet "$entry"; then left "$entry enabled"; fi
    done <<< "$(owned "$receipt" services)"
    while read -r entry; do
        if [[ -n $entry && -e $entry ]]; then left "$entry"; fi
    done <<< "$(owned "$receipt" homes; owned "$receipt" sources; owned "$receipt" repos)"
}

check_workstation() {
    # Every block's metapackage, then the tools, repositories and services in every mise.toml.
    for list in provisioning/*/packages; do
        block=${list%/packages}
        test "$(dpkg-query -W -f '${db:Status-Abbrev}' "osyx-${block##*/}")" = 'ii '
    done
    for declaration in provisioning/*/mise.toml; do
        mise -C "${declaration%/*}" bootstrap status --missing
    done
    cmp home/flavors/generate.py "$HOME/flavors/generate.py"
    test -s "$HOME/.zshrc"
    systemctl is-enabled docker
    systemctl is-active docker
    sudo docker info >/dev/null
    test "$(getent passwd smoke | cut -d: -f7)" = /usr/bin/zsh
    test -s "$HOME/flavors/theme-names.toml"
    test -s "$HOME/.local/share/themes/Catppuccin-Dark-Macchiato-BL-LB/gtk-3.0/gtk.css"
    fc-list -f '%{file}\n' | grep '^/usr/share/fonts/osyx/' >/dev/null
    for block in essentials development terminal shell wallpaper; do
        test -s "$config/osyx-$block.toml"
    done
    grep -Fx 'ID=osyx' /etc/os-release
    grep -Fx 'ID_LIKE=debian' /etc/os-release
    test -s /usr/share/icons/hicolor/scalable/apps/osyx.svg
}

# Running it again on a provisioned machine changes nothing.
check_unchanged() {
    local output
    output=$("$@" 2>&1)
    printf '%s\n' "$output"
    if grep -F -e '[run]' -e '[write]' <<< "$output"; then
        return 1
    fi
    test "$(grep -c 'already installed' <<< "$output")" = "$blocks"
}

./provisioning/bootstrap
check_workstation
test ! -e "$personal"
test ! -e "$config/personal.toml"
check_unchanged ./provisioning/bootstrap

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

# The core blocks are the OS, so they refuse to come off.
osyx uninstall branding && exit 1
osyx uninstall && exit 1

# Each optional block comes off without a trace and goes back on.
mapfile -t optional < <(sed -n 's/.*Block("\([a-z]*\)", optional=True).*/\1/p' provisioning/blocks.py)
test "${#optional[@]}" -gt 0
for block in "${optional[@]}"; do
    receipt=$(sudo cat "/var/lib/osyx/$block/receipt.json" 2>/dev/null || echo '{}')
    osyx uninstall "$block"
    check_removed "$block" "$receipt"
    osyx install "$block"
done
check_workstation
