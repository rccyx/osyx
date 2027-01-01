#!/usr/bin/env bash
# runs a command as smoke inside the container .github/actions/base-distro booted,
# from a directory under /workspace.
# usage: base-distro.sh <directory> <command> [arguments...]
set -euo pipefail

directory=$1
shift
# compiler-cache/restore puts these there, builds pick them up on their own
compilers=()
if [[ -d "${RUNNER_TEMP:-}/osyx-ci" ]]; then
    compilers=(
        --env CMAKE_C_COMPILER_LAUNCHER=/opt/osyx-ci/ccache
        --env CMAKE_CXX_COMPILER_LAUNCHER=/opt/osyx-ci/ccache
        --env CCACHE_DIR=/opt/osyx-ci/cache/ccache
        --env CCACHE_MAXSIZE=500M
        --env RUSTC_WRAPPER=/opt/osyx-ci/sccache
        --env SCCACHE_DIR=/opt/osyx-ci/cache/sccache
        --env SCCACHE_CACHE_SIZE=1G
        # it stops after 10 quiet minutes otherwise and forgets its hits
        --env SCCACHE_IDLE_TIMEOUT=0
    )
fi
# clang-21 and its tools live outside the default PATH, like on a workstation
exec docker exec -i --user smoke \
    --env HOME=/home/smoke \
    --env DEBIAN_FRONTEND=noninteractive \
    --env PATH=/usr/lib/llvm-21/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin \
    "${compilers[@]}" \
    --workdir "/workspace/$directory" \
    base-distro "$@"
