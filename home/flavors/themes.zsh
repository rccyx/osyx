_OSYX_THEME_ROOT="${${(%):-%x}:A:h}"
_OSYX_RELOAD_FILE="${_OSYX_THEME_ROOT:h}/.cache/zsh-reload-trigger"
_OSYX_LAST_RELOAD=''
if [[ -r "$_OSYX_RELOAD_FILE" ]]; then
  _OSYX_LAST_RELOAD=$(<"$_OSYX_RELOAD_FILE")
fi

themes() {
  if [[ "$1" == (add|remove|rm) ]]; then
    themes-pick "$@"
    return
  fi
  python3 "$_OSYX_THEME_ROOT/generate.py" apply "$@" || return
  _osyx_restart_zsh
}

_osyx_restart_zsh() {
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

_osyx_theme_changed() {
  [[ -r "$_OSYX_RELOAD_FILE" && "$(<"$_OSYX_RELOAD_FILE")" != "$_OSYX_LAST_RELOAD" ]]
}

_osyx_autoreload() {
  _osyx_theme_changed || return 0
  _osyx_restart_zsh
}

TRAPUSR1() {
  # leave zle before precmd replaces the shell so terminal modes are restored
  if zle && _osyx_theme_changed; then
    zle .send-break
  fi
  return 0
}

_osyx_apply_dircolors
autoload -Uz add-zsh-hook
add-zsh-hook precmd _osyx_autoreload
