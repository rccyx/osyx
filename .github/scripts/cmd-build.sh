#!/usr/bin/env bash
# compiles every tool like provisioning/builtins/cmd/install does, so that block finds
# its work done. A different flag or folder in here makes provisioning slower, but NEVER  wrong
set -euo pipefail

test -f /.dockerenv
test "$(id -un)" = smoke
cd /workspace
export PATH="$HOME/.local/bin:$HOME/.local/share/mise/shims:$PATH"
export MISE_YES=1

./provisioning/base/essentials/install
./provisioning/runtimes/rust/install

cd cmd
export CARGO_TARGET_DIR=$HOME/.cache/osyx/cmd
just _setup-apt
mapfile -t tools < <(./workspace.py tools)
for tool in "${tools[@]}"; do
    echo "::group::$tool"
    cargo build --package "$tool" --bins --release --locked
    echo "::endgroup::"
done
