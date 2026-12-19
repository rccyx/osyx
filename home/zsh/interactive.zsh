# make a dir and go into it
mdd() {
  (( $# == 1 )) || { print -u2 'usage: mdd directory'; return 2; }
  mkdir -p -- "$1" && cd -- "$1"
}

# deep inside monorepo/package/lib/something/other/thing/deep/more don't know where .git root is? 
# this snaps you right back
groot() {
  local root
  root=$(git rev-parse --show-toplevel) && cd -- "$root"
}

# por favor
please() {
  local previous
  previous=$(fc -ln -1) || return
  sudo "${(@Q)${(z)previous}}"
}

# the reason is we need GNU install available to scripts and the interactive shortcut to users.
alias install=osyx-install
alias logout='"$HOME/.local/bin/logout"'
alias suspend='"$HOME/.local/bin/suspend"'
compdef _git gck
if (( $+commands[le] )); then
  source <(command le --shell-init zsh)
fi
