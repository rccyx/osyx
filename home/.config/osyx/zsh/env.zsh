# Your own tool paths go here. This loads before everything else in Zsh.
export GOPATH="${GOPATH:-$HOME/go}"
export EDITOR="${EDITOR:-nvim}"
path+=(
  "$GOPATH/bin"
  "$HOME/.cargo/bin"
)

# Add a folder only when it's there:
# if [[ -d "$HOME/my-tool/bin" ]]; then
#   path+=("$HOME/my-tool/bin")
# fi
