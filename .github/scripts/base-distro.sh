#!/usr/bin/env bash
# runs a command as smoke inside the container .github/actions/base-distro booted,
# from a directory under /workspace.
# usage: base-distro.sh <directory> <command> [arguments...]
set -euo pipefail

directory=$1
shift
# clang-21 and its tools live outside the default PATH, like on a workstation
exec docker exec -i --user smoke \
    --env HOME=/home/smoke \
    --env DEBIAN_FRONTEND=noninteractive \
    --env PATH=/usr/lib/llvm-21/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin \
    --workdir "/workspace/$directory" \
    base-distro "$@"
