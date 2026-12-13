# ───────────────────────────────
# Tools — shell integrations
# Starship prompt and fzf defaults.
# ───────────────────────────────

# Starship prompt
export STARSHIP_CONFIG="$HOME/.config/starship.toml"
if (( $+commands[starship] )); then
  eval "$(starship init zsh)"
fi

# Debian installs fd as fdfind.
export FZF_DEFAULT_COMMAND='fdfind --type f --hidden --exclude .git'
export FZF_DEFAULT_OPTS='
  --layout=reverse
  --border=rounded
  --margin=2
  --padding=1
  --prompt=" "
  --pointer="▶"
  --marker="✓"
  --preview-window=hidden
  --color="bg+:-1,bg:-1,fg:-1,fg+:#ffffff,hl:#707070,hl+:#ffffff,header:bold:#909090,prompt:#ffffff,pointer:#ffffff,border:#404040"
'
