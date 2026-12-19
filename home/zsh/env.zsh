export ZSH="$HOME/.oh-my-zsh"
plugins=(
  git
  zsh-autosuggestions
  zsh-syntax-highlighting
)

# Shell commands take precedence over the system path.
typeset -U PATH path
path=("$HOME/.local/bin" "${XDG_CONFIG_HOME:-$HOME/.config}/osyx/bin" $path)
export PATH
if (( $+commands[mise] )); then
  eval "$(mise activate zsh)"
fi

export EDITOR=nvim

if [[ -n "$SSH_CONNECTION" ]]; then
  export PINENTRY_USER_DATA='USE_CURSES=1'
fi

if _zsh_tty=$(tty 2>/dev/null); then
  export GPG_TTY="$_zsh_tty"
fi
unset _zsh_tty

if [[ -r /etc/zsh_command_not_found ]]; then
  source /etc/zsh_command_not_found
fi

# put your private env files in ~/.config/osyx/zsh/... and hook them here
typeset _osy_env="${XDG_CONFIG_HOME:-$HOME/.config}/osyx/zsh/env.zsh"
if [[ -r "$_osy_env" ]]; then
  source "$_osy_env"
fi
unset _osy_env
