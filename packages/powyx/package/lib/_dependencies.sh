#!/usr/bin/env bash

POWYX_PACKAGES=(
  build-essential
  clang
  cmake
  ninja-build
  qt6-base-dev
  qt6-declarative-dev
  libqt6svg6
  qt6-svg-plugins
  qml6-module-qtqml
  qml6-module-qtqml-workerscript
  qml6-module-qtquick
  qml6-module-qtquick-window
  qml6-module-qtquick-controls
  qml6-module-qtquick-templates
  qml6-module-qtquick-layouts
  qml6-module-qt5compat-graphicaleffects
  qt6-wayland
  libtomlplusplus-dev
)

POWYX_DEV_PACKAGES=(
  clang-format
  clang-tidy
  qt6-declarative-dev-tools
  libclang-rt-dev
  cppcheck
  just
  python3
  shellcheck
)

_powyx_apt() {
  if (( EUID == 0 )); then
    apt-get "$@"
    return
  fi
  _powyx_require_command sudo
  sudo apt-get "$@"
}

_powyx_install_dependencies() {
  local dev="$1"
  local -a packages=("${POWYX_PACKAGES[@]}")
  local -a missing=()
  local package

  [[ -r /etc/os-release ]] || _powyx_fail "cannot identify distribution"
  if ! grep -Eq '^ID=(debian|"debian")$' /etc/os-release; then
    _powyx_fail "automatic dependencies require Debian. use --no-install-deps"
  fi
  _powyx_require_command apt-get
  _powyx_require_command dpkg-query

  if [[ "$dev" == true ]]; then
    packages+=("${POWYX_DEV_PACKAGES[@]}")
  fi
  for package in "${packages[@]}"; do
    if ! dpkg-query -W -f='${Status}' "$package" 2>/dev/null | grep -qx 'install ok installed'; then
      missing+=("$package")
    fi
  done
  if (( ${#missing[@]} > 0 )); then
    _powyx_apt update
    _powyx_apt install -y --no-install-recommends "${missing[@]}"
  fi
}
