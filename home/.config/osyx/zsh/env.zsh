export LANG=en_US.UTF-8
export LANGUAGE=en_US:en
export LC_ALL=en_US.UTF-8

# These paths are for my own tools. Adapt them to your installation.
if [[ -d "$HOME/.tfenv/bin" ]]; then
  path+=("$HOME/.tfenv/bin")
fi

if [[ -d "$HOME/.bun/bin" ]]; then
  export BUN_INSTALL="$HOME/.bun"
  path+=("$BUN_INSTALL/bin")
fi

if [[ -d "$HOME/mathlab/MATLAB/R2024b/bin" ]]; then
  path+=("$HOME/mathlab/MATLAB/R2024b/bin")
fi

if [[ -d "$HOME/.console-ninja/.bin" ]]; then
  path+=("$HOME/.console-ninja/.bin")
fi

# Conda and NVM load only when their local files exist.
if [[ -d "$HOME/miniconda3/bin" ]]; then
  path+=("$HOME/miniconda3/bin")
fi
if [[ -r "$HOME/miniconda3/etc/profile.d/conda.sh" ]]; then
  source "$HOME/miniconda3/etc/profile.d/conda.sh"
fi

if [[ -s "$HOME/.nvm/nvm.sh" ]]; then
  export NVM_DIR="$HOME/.nvm"
  source "$NVM_DIR/nvm.sh"
fi

# Personal tool installations and user-installed global commands.
export PNPM_HOME="${XDG_DATA_HOME:-$HOME/.local/share}/pnpm"
export GOPATH="${GOPATH:-$HOME/go}"
path+=(
  "$PNPM_HOME/bin"
  "$PNPM_HOME"
  "$GOPATH/bin"
  "$HOME/.cargo/bin"
  /usr/local/go/bin
)

path+=("$HOME/.nix-profile/bin")
# Make system themes and fonts visible to Nix apps.
typeset -aU _nix_data_dirs
_nix_data_dirs=("${(@s.:.)${XDG_DATA_DIRS:-/usr/local/share:/usr/share}}" "$HOME/.nix-profile/share")
export XDG_DATA_DIRS="${(j.:.)_nix_data_dirs}"
unset _nix_data_dirs
export NIXPKGS_ALLOW_UNFREE=1

# Prefer the multi-user profile when a daemon installation is present.
if [[ -r /nix/var/nix/profiles/default/etc/profile.d/nix-daemon.sh ]]; then
  source /nix/var/nix/profiles/default/etc/profile.d/nix-daemon.sh
elif [[ -r "$HOME/.nix-profile/etc/profile.d/nix.sh" ]]; then
  source "$HOME/.nix-profile/etc/profile.d/nix.sh"
fi
