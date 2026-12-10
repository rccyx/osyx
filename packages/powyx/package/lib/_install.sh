#!/usr/bin/env bash

_powyx_install_binary() {
  local bin_dir="$HOME/.local/bin"
  local staging

  mkdir -p -- "$bin_dir"
  staging="$(mktemp "$bin_dir/.powyx.XXXXXX")"
  (
    trap 'rm -f -- "$staging"' EXIT
    install -m 0755 "$POWYX_REPO_DIR/build/release/powyx" "$staging"
    mv -fT -- "$staging" "$bin_dir/powyx"
  )
}

_powyx_install_config() {
  local config_home="${XDG_CONFIG_HOME:-$HOME/.config}"
  local config_dir="$config_home/osyx/powyx"
  local name target staging

  [[ "$config_home" = /* && "$config_home" != / ]] || _powyx_fail "invalid XDG_CONFIG_HOME"
  mkdir -p -- "$config_dir"
  for name in config.toml theme.toml; do
    target="$config_dir/$name"
    if [[ -e "$target" || -L "$target" ]]; then
      printf 'powyx: preserved %s\n' "$target"
      continue
    fi

    staging="$(mktemp "$config_dir/.powyx.XXXXXX")"
    (
      trap 'rm -f -- "$staging"' EXIT
      install -m 0644 "$POWYX_REPO_DIR/config/$name" "$staging"
      # link atomically without replacing a config created by another installer.
      if ! ln -T -- "$staging" "$target"; then
        [[ -e "$target" || -L "$target" ]] || _powyx_fail "cannot install config: $target"
      fi
    )
  done
}
