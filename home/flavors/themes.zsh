_OSYX_THEME_ROOT="${${(%):-%x}:A:h}"
_OSYX_RELOAD_FILE="$HOME/.cache/zsh-reload-trigger"

themes() {
  python3 "$_OSYX_THEME_ROOT/generate.py" apply "$@" || return

  [[ -o interactive && -t 1 ]] || return 0

  local -a flags=(-i)
  [[ -o login ]] && flags+=(-l)
  clear
  exec zsh "${flags[@]}"
}

_osyx_apply_dircolors() {
  local colors
  colors=$(dircolors "$HOME/.dircolors" 2>/dev/null) || return 0
  eval "$colors"
}

_osyx_autoreload() {
  [[ -f "$_OSYX_RELOAD_FILE" ]] || return 0

  local stamp
  stamp=$(<"$_OSYX_RELOAD_FILE")
  [[ "$stamp" != "${_OSYX_LAST_RELOAD:-}" ]] || return 0

  _OSYX_LAST_RELOAD="$stamp"
  _osyx_apply_dircolors

  if [[ -o zle ]]; then
    zle -I 2>/dev/null || true
    zle reset-prompt 2>/dev/null || true
  fi
}

TRAPUSR1() {
  _osyx_autoreload
  return 0
}

_osyx_apply_dircolors
autoload -Uz add-zsh-hook
add-zsh-hook precmd _osyx_autoreload
