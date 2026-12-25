#!/usr/bin/env bash
# tests the whole machine, or one block on its own
# usage: provisioning-test.sh [block [install|uninstall]]
set -euo pipefail

test -f /.dockerenv
test "$(id -un)" = smoke
cd /workspace
export PATH="$HOME/.local/bin:$PATH"
export MISE_YES=1
export CI=true
export DEBIAN_FRONTEND=noninteractive
timeout 90 systemctl is-system-running --wait || test "$(systemctl is-system-running)" = degraded

# the home block only copies files Git tracks
git init --quiet
git add --force home

identity="$HOME/.config/osyx/git/user.conf"
config="$HOME/.config/mise/conf.d"
# the builders have their own CI, and compiling them twice takes ages
builders=(gcc hyprland)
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
    (cd provisioning && mise -C essentials exec -- just "$@")
}

# asks blocks.py, like: ask 'print(len(BLOCKS))'
ask() {
    mise -C provisioning/essentials exec -- \
        uv run --locked --all-packages --directory "$PWD" python -c \
        "from provisioning.blocks import BLOCKS; $1"
}

bootstrap() {
    ./provisioning/bootstrap --without "${builders[@]}"
}

# a block is a folder, or sits inside one
directory_of() {
    if [[ -d provisioning/$1 ]]; then echo "provisioning/$1"; else echo provisioning/*/"$1"; fi
}

installed() {
    dpkg-query -W -f '${db:Status-Abbrev}' "$1" 2>/dev/null | grep -q '^ii'
}

# prints one kind of entry from a receipt
owned() {
    python3 -c 'import json, sys; print(*json.loads(sys.argv[1]).get(sys.argv[2], []), sep="\n")' "$1" "$2"
}

# whatever the receipt says the block added has to be gone
check_removed() {
    local block=$1 receipt=$2 entry
    local directory
    directory=$(directory_of "$block")
    left() {
        echo "uninstall $block left $1 behind" >&2
        return 1
    }
    if [[ -e /var/lib/osyx/$block ]]; then left "its receipt"; fi
    if [[ -f $directory/packages ]] && installed "osyx-$block"; then left "osyx-$block"; fi
    if [[ -f $directory/mise.toml ]] && mise -C "$directory" bootstrap status --missing; then
        left "its mise tools"
    fi
    while read -r entry; do
        if [[ -n $entry && -e $entry ]]; then left "$entry"; fi
    done <<< "$(owned "$receipt" homes; owned "$receipt" sources; owned "$receipt" repos)"
    for entry in ${debs[$block]:-}; do
        if installed "$entry"; then left "$entry"; fi
    done
    while read -r entry; do
        if [[ -n $entry && ( -e $entry || -L $entry ) ]]; then left "$entry"; fi
    done <<< "${3:-}"
    for entry in "${portable[@]}"; do
        if [[ $entry == "$block" && ( -e /opt/$entry || -e /usr/local/bin/$entry ) ]]; then left "its files"; fi
    done
}

check_installed() {
    local block=$1 entry
    local directory
    directory=$(directory_of "$block")
    if [[ -f $directory/packages ]]; then installed "osyx-$block"; fi
    if [[ -f $directory/mise.toml ]]; then
        mise -C "$directory" bootstrap status --missing
    fi
    for entry in ${debs[$block]:-}; do installed "$entry"; done
    for entry in "${portable[@]}"; do
        if [[ $entry == "$block" ]]; then
            test -x "/usr/local/bin/$entry"
            test -x "/opt/$entry"
        fi
    done
}

check_workstation() {
    local block
    for block in "${blocks[@]}"; do check_installed "$block"; done
    cmp home/flavors/generate.py "$HOME/flavors/generate.py"
    test -s "$HOME/.zshrc"
    systemctl is-enabled docker
    systemctl is-active docker
    sudo docker info >/dev/null
    brave-browser --version
    chromium --version
    code --version
    test "$(getent passwd smoke | cut -d: -f7)" = /usr/bin/zsh
    test -s "$HOME/flavors/theme-names.toml"
    test -s "$HOME/.local/share/themes/Catppuccin-Dark-Macchiato-BL-LB/gtk-3.0/gtk.css"
    fc-list -f '%{file}\n' | grep '^/usr/share/fonts/osyx/' >/dev/null
    for block in essentials node pnpm bun go rust gh terminal shell wallpaper lookas; do
        test -s "$config/osyx-$block.toml"
    done
    grep -Fx 'ID=osyx' /etc/os-release
    grep -Fx 'ID_LIKE=debian' /etc/os-release
    test -s /usr/share/icons/hicolor/scalable/apps/osyx.svg
}

# a second run can't change anything
# usage: check_unchanged <how many blocks> <command...>
check_unchanged() {
    local output count=$1
    shift
    output=$("$@" 2>&1)
    printf '%s\n' "$output"
    if grep -F -e '[run]' -e '[write]' <<< "$output"; then
        return 1
    fi
    test "$(grep -c 'already installed' <<< "$output")" = "$count"
}

# what sits in the home folder, minus mise and what every block shares
home_entries() {
    find "$HOME" "$HOME/.config" -mindepth 1 -maxdepth 1 \
        ! -path "$HOME/.config" ! -path "$HOME/.local" ! -path "$HOME/.cache" \
        ! -path "$HOME/.config/mise" | sort
}

# every file a compiled block put on the machine
built() {
    python3 -c 'import json, sys
for path in sys.argv[1:]: print(*json.load(open(path))["files"], sep="\n")' "/var/lib/osyx-builders/$1"/*.json
}

# bootstrap with only these blocks, the way the OS installer runs it
only() {
    local others
    mapfile -t others < <(ask "print(*(b.name for b in BLOCKS if b.name not in '$*'.split()), sep='\n')")
    ./provisioning/bootstrap --without "${others[@]}"
}

install_block() {
    local block=$1 directory needs others=()
    for directory in provisioning/*/; do
        directory=$(basename "$directory")
        case $directory in
            essentials | engine | __pycache__) ;;
            *) others+=("$directory") ;;
        esac
    done
    # only essentials, the least a machine has before anyone names a block
    ./provisioning/bootstrap --without "${others[@]}"
    read -ra needs <<< "$(ask "print(*next(b.needs for b in BLOCKS if b.name == '$block'))")"
    if [[ " ${builders[*]} " == *" $block "* ]]; then
        only essentials "${needs[@]}" "$block"
        check_unchanged "$((${#needs[@]} + 2))" only essentials "${needs[@]}" "$block"
        return
    fi
    if (( ${#needs[@]} )); then osyx install "${needs[@]}"; fi
    mkdir -p "$HOME/.config"
    before=$(home_entries)

    osyx install "$block"
    check_installed "$block"
    check_unchanged "$((${#needs[@]} + 1))" osyx install "$block"
}

uninstall_block() {
    local block=$1 receipt target files="" left
    if [[ $(ask "print(next(b.stays for b in BLOCKS if b.name == '$block'))") == True ]]; then
        if osyx uninstall "$block"; then
            echo "$block is part of the OS, it can't come off" >&2
            return 1
        fi
        return 0
    fi
    receipt=$(sudo cat "/var/lib/osyx/$block/receipt.json" 2>/dev/null || echo '{}')
    target=$(owned "$receipt" target)
    if [[ -n $target ]]; then files=$(built "$target"); fi
    osyx uninstall "$block"
    check_removed "$block" "$receipt" "$files"
    if [[ -f $(directory_of "$block")/mise.toml ]]; then
        left=$(comm -13 <(printf '%s\n' "$before") <(home_entries))
        if [[ -n $left ]]; then
            printf 'uninstall %s left this in the home folder:\n%s\n' "$block" "$left" >&2
            return 1
        fi
    fi
}

if (( $# )); then
    if [[ ${2:-install} == install ]]; then install_block "$1"; fi
    if [[ ${2:-uninstall} == uninstall ]]; then uninstall_block "$1"; fi
    exit
fi

bootstrap
mapfile -t blocks < <(ask 'print(*(b.name for b in BLOCKS), sep="\n")' |
    grep -vxF "$(printf '%s\n' "${builders[@]}")")
check_workstation
check_unchanged "${#blocks[@]}" bootstrap

# edits in home have to survive another run
echo '# local settings' >> "$identity"
echo '# local settings' >> "$HOME/.zshrc"
saved=$(sha256sum "$identity" "$HOME/.zshrc")
check_unchanged "${#blocks[@]}" bootstrap
printf '%s\n' "$saved" | sha256sum --check

# core blocks are the OS, so they refuse to come off
osyx uninstall branding && exit 1
osyx uninstall && exit 1

# every block that can come off does it clean and goes back on
mapfile -t removable < <(ask 'print(*(b.name for b in BLOCKS if not b.stays), sep="\n")' |
    grep -vxF "$(printf '%s\n' "${builders[@]}")")
test "${#removable[@]}" -gt 0
for block in "${removable[@]}"; do
    receipt=$(sudo cat "/var/lib/osyx/$block/receipt.json" 2>/dev/null || echo '{}')
    osyx uninstall "$block"
    check_removed "$block" "$receipt"
    osyx install "$block"
done
check_workstation
