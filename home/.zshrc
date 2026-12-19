typeset _zsh_config_root="${${(%):-%N}:A:h}"
typeset _osy_config_root="${XDG_CONFIG_HOME:-$HOME/.config}/osyx"
typeset _zsh_file

_zsh_load_exported_env() {
  emulate -L zsh
  setopt allexport
  local env_directory="$_osy_config_root/.exported"
  local env_file
  local -U env_files=(
    "$env_directory"/.env(N.)
    "$env_directory"/*.env(N.)
    "$env_directory"/.env.*(N.)
  )

  for env_file in "${env_files[@]}"; do
    [[ -r "$env_file" ]] || continue
    source "$env_file" || return
  done
}
_zsh_load_exported_env
unfunction _zsh_load_exported_env

# Environment and completion must precede integrations and function definitions.
source "$_zsh_config_root/zsh/env.zsh"
source "$ZSH/oh-my-zsh.sh"
source "$_zsh_config_root/zsh/core.zsh"
source "$_zsh_config_root/zsh/tools.zsh"

source "$_zsh_config_root/zsh/interactive.zsh"

for _zsh_file in "$_zsh_config_root"/*/themes.zsh(N.); do
  source "$_zsh_file"
done

for _zsh_file in "$_osy_config_root"/zsh/*.zsh(N.); do
  # env.zsh is loaded earlier, before Oh My Zsh.
  [[ "${_zsh_file:t}" == env.zsh || ! -r "$_zsh_file" ]] && continue
  source "$_zsh_file"
done

ulimit -c 0
unset _zsh_config_root _osy_config_root _zsh_file
