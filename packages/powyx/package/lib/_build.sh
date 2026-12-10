#!/usr/bin/env bash

_powyx_configure() {
  _powyx_require_command cmake
  _powyx_require_command ninja
  cmake --fresh --preset "$1"
}

_powyx_build() {
  (
    cd -- "$POWYX_REPO_DIR" || _powyx_fail "cannot enter source directory"
    _powyx_configure "$1"
    cmake --build --preset "$1"
  )
}
