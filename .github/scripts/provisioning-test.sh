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

# Everything provisioning can touch, so uninstall can be compared against a clean host.
snapshot() {
    mkdir -p "$1"
    dpkg-query -W -f '${Package}\n' | sort > "$1/packages"
    getent passwd smoke | cut -d: -f7 > "$1/shell"
    (cd "$HOME" && find . -path ./.cache -prune -o \( -type f -o -type l \) -print | sort) > "$1/home"
    find /etc/apt/sources.list.d /etc/apt/keyrings /etc/apt/trusted.gpg.d /usr/share/keyrings -print 2>/dev/null | sort > "$1/sources" || :
    systemctl list-unit-files --state=enabled --no-legend | awk '{ print $1 }' | sort > "$1/services"
    find /etc/os-release /etc/issue /etc/issue.net /etc/motd -exec sha256sum {} + 2>/dev/null > "$1/branding" || :
    find /usr/share/fonts /usr/share/icons/hicolor -print 2>/dev/null | sort > "$1/shared" || :
    test ! -e /var/lib/osyx || find /var/lib/osyx -print | sort > "$1/state"
    apt-mark showmanual | sort > "$1/manual"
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

# Home files are config and stay on uninstall: every tracked file in home/,
# what its .j2 files render to, and what the flavors generator writes.
config() {
    {
        git -C home ls-files
        git -C home ls-files | sed -n 's/\.j2$//p'
        sed -n 's/^ *"[^"]*\.j2": "\(.*\)",$/\1/p' home/flavors/generator/config.py
    } | sed 's#^#./#' | sort -u
}

compare() {
    local file
    for file in "$1"/*; do
        [[ ${file##*/} == home ]] || diff -u "$file" "$2/${file##*/}"
    done
    # nothing of the user's is gone, and nothing but config was left behind.
    comm -23 "$1/home" "$2/home" | diff -u /dev/null -
    comm -13 "$1/home" "$2/home" | awk '!/^\.\/flavors\//' |
        comm -23 - <(config) | diff -u /dev/null -
}

snapshot /tmp/clean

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

# One block comes off and goes back on by itself.
snapshot /tmp/branded
osyx uninstall branding
grep -Fx 'ID=debian' /etc/os-release
test ! -e /usr/share/icons/hicolor/scalable/apps/osyx.svg
osyx install branding
snapshot /tmp/rebranded
compare /tmp/branded /tmp/rebranded

# Everything comes off, and the host matches what it was before bootstrap.
osyx uninstall
snapshot /tmp/removed
compare /tmp/clean /tmp/removed
test ! -e /var/lib/osyx
