#!/usr/bin/env bash
# what the installer has by the time it reaches Rust code, plus its formatter and linter
set -euo pipefail

test -f /.dockerenv
test "$(id -un)" = smoke
cd /workspace
export PATH="$HOME/.local/bin:$HOME/.local/share/mise/shims:$PATH"
export MISE_YES=1

./provisioning/base/essentials/install
./provisioning/runtimes/rust/install
mise exec -- rustup component add --toolchain 1.95.0 clippy rustfmt
