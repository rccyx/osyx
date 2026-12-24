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

identity="$HOME/.config/osyx/git/user.conf"
config="$HOME/.config/mise/conf.d"
# the builders have their own CI, and compiling them twice takes ages
builders=(gcc hyprland)
blocks=$(find provisioning/core provisioning/apps -mindepth 1 -maxdepth 1 -type d ! -name '.*' ! -name __pycache__ | wc -l)
blocks=$((blocks - ${#builders[@]}))
# what the makers' own files install, their receipts don't list it
declare -A debs=(
    [docker]="docker-ce docker-ce-cli containerd.io"
    [brave]="brave-browser brave-keyring"
    [vscode]="code"
    [obsidian]="obsidian"
    [localsend]="localsend"
)
# Obsidian has no .deb for arm64, it goes to /opt like Chromium
portable=(chromium)
if [[ $(dpkg --print-architecture) == arm64 ]]; then
    unset 'debs[obsidian]'
    portable+=(obsidian)
fi

osyx() {
    (cd provisioning && mise -C core/essentials exec -- just "$@")
}

bootstrap() {
    ./provisioning/bootstrap --without "${builders[@]}"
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
    local directory=(provisioning/*/"$block")
    left() {
        echo "uninstall $block left $1 behind" >&2
        return 1
    }
    if [[ -e /var/lib/osyx/$block ]]; then left "its receipt"; fi
    if [[ -f ${directory[0]}/packages ]] && installed "osyx-$block"; then left "osyx-$block"; fi
    if [[ -f ${directory[0]}/mise.toml ]] && mise -C "${directory[0]}" bootstrap status --missing; then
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
    for entry in ${debs[$block]:-}; do
        if installed "$entry"; then left "$entry"; fi
    done
    for entry in "${portable[@]}"; do
        if [[ $entry == "$block" && ( -e /opt/$entry || -e /usr/local/bin/$entry ) ]]; then left "its files"; fi
    done
}

check_workstation() {
    # Every block's metapackage, then the tools, repositories and services in every mise.toml.
    for list in provisioning/*/*/packages; do
        block=${list%/packages}
        test "$(dpkg-query -W -f '${db:Status-Abbrev}' "osyx-${block##*/}")" = 'ii '
    done
    for declaration in provisioning/*/*/mise.toml; do
        mise -C "${declaration%/*}" bootstrap status --missing
    done
    cmp home/flavors/generate.py "$HOME/flavors/generate.py"
    test -s "$HOME/.zshrc"
    systemctl is-enabled docker
    systemctl is-active docker
    sudo docker info >/dev/null
    for entry in $(printf '%s ' "${debs[@]}"); do installed "$entry"; done
    for entry in "${portable[@]}"; do test -x "/usr/local/bin/$entry" && test -x "/opt/$entry"; done
    brave-browser --version
    chromium --version
    code --version
    test "$(getent passwd smoke | cut -d: -f7)" = /usr/bin/zsh
    test -s "$HOME/flavors/theme-names.toml"
    test -s "$HOME/.local/share/themes/Catppuccin-Dark-Macchiato-BL-LB/gtk-3.0/gtk.css"
    fc-list -f '%{file}\n' | grep '^/usr/share/fonts/osyx/' >/dev/null
    for block in essentials development terminal shell wallpaper lookas; do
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

bootstrap
check_workstation
check_unchanged bootstrap

# Reapplying must preserve local edits.
echo '# local settings' >> "$identity"
echo '# local settings' >> "$HOME/.zshrc"
saved=$(sha256sum "$identity" "$HOME/.zshrc")
check_unchanged bootstrap
printf '%s\n' "$saved" | sha256sum --check

# The core blocks are the OS, so they refuse to come off.
osyx uninstall branding && exit 1
osyx uninstall && exit 1

# Each optional block comes off without a trace and goes back on.
mapfile -t optional < <(mise -C provisioning/core/essentials exec -- \
    uv run --locked --all-packages --directory "$PWD" python -c \
    'from provisioning.blocks import BLOCKS; print(*(b.name for b in BLOCKS if b.optional), sep="\n")' |
    grep -vxF "$(printf '%s\n' "${builders[@]}")")
test "${#optional[@]}" -gt 0
for block in "${optional[@]}"; do
    receipt=$(sudo cat "/var/lib/osyx/$block/receipt.json" 2>/dev/null || echo '{}')
    osyx uninstall "$block"
    check_removed "$block" "$receipt"
    osyx install "$block"
done
check_workstation
