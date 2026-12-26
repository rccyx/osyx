#!/usr/bin/env bash
# everything on, everything again, everything off, everything off again.
# gcc and Hyprland compile for hours, so the builders workflow has them
set -euo pipefail

test -f /.dockerenv
test "$(id -un)" = smoke
cd /workspace
export PATH="$HOME/.local/bin:$HOME/.local/share/mise/shims:$PATH"
export MISE_YES=1
export XDG_RUNTIME_DIR=/run/user/$(id -u)

./provisioning/base/essentials/install
./packages/blocks/install

cd provisioning
folders=(base runtimes)
for folder in desktop/*/; do
    case $folder in desktop/gcc/ | desktop/hyprland/) ;; *) folders+=("${folder%/}") ;; esac
done
folders+=(terminal editor builtins apps)

# the last line a block prints says what it did
every_block_says() {
    awk -v want="$1$" '
        function check() { if (block != "" && last !~ want) { print "::error::" block ": " last; bad = 1 } }
        /^(install|uninstall) · / { check(); block = $3 }
        NF { last = $0 }
        END { check(); exit bad || block == "" }'
}

blocks install "${folders[@]}"
blocks install "${folders[@]}" | tee /tmp/again
every_block_says 'already installed' < /tmp/again

# essentials takes sudo and Git with it, so it goes last and on its own
rest=()
for folder in base/*/; do
    [[ $folder == base/essentials/ ]] || rest+=("${folder%/}")
done
rest+=("${folders[@]:1}")
blocks uninstall "${rest[@]}"
blocks uninstall "${rest[@]}" | tee /tmp/again
every_block_says 'not installed' < /tmp/again
blocks uninstall base/essentials
blocks uninstall base/essentials | grep -Fx 'essentials not installed'
