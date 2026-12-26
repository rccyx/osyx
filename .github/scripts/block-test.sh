#!/usr/bin/env bash
# runs one block's install or uninstall twice, the second time can't change anything
# because everything here is supposed to be idempotent
# usage: block-test.sh <folder> install|uninstall
set -euo pipefail

test -f /.dockerenv
test "$(id -un)" = smoke
cd /workspace
export PATH="$HOME/.local/bin:$HOME/.local/share/mise/shims:$PATH"
export MISE_YES=1

folder=$1 action=$2
name=$(basename "$folder")
if [[ $action == install ]]; then again="$name already installed"; else again="$name not installed"; fi

./provisioning/base/essentials/install
./packages/blocks/install
blocks "$action" "$folder"
blocks "$action" "$folder" | tee /tmp/again
grep -Fx "$again" /tmp/again
