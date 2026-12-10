#!/usr/bin/env bash

_powyx_fail() {
  printf 'powyx: %s\n' "$1" >&2
  exit 1
}

_powyx_report_failure() {
  printf 'powyx: %s (line %s, status %s)\n' "$BASH_COMMAND" "$1" "$2" >&2
}

trap '_powyx_report_failure "$LINENO" "$?"' ERR

_powyx_require_home() {
  [[ "${HOME:-}" = /* && "$HOME" != / ]] || _powyx_fail "HOME must be an absolute user directory"
}

_powyx_require_command() {
  command -v "$1" >/dev/null 2>&1 || _powyx_fail "missing command: $1"
}
