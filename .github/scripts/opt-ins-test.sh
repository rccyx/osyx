#!/usr/bin/env bash
# every opt-in block goes on, stays on, and comes off clean
set -euo pipefail

test -f /.dockerenv
test "$(id -un)" = smoke
cd /workspace
export PATH="$HOME/.local/bin:$HOME/.local/share/mise/shims:$PATH"
export MISE_YES=1
export DEBIAN_FRONTEND=noninteractive
opt_ins=home/.config/osyx/provisioning/blocks

./provisioning/base/essentials/install
./packages/blocks/install
./provisioning/runtimes/rust/install

# apt sources, keys, /opt and the tools mise shows everywhere
leftovers() {
    sudo find /etc/apt /usr/share/keyrings /opt /usr/local/bin "$HOME/.config/mise" "$HOME/.config/btop" \
        "$HOME/.config/osyx/zsh" "$HOME/.local/bin" "$HOME/.local/lib" \
        ! -type d 2>/dev/null | sort || true
}

works() {
    case $1 in
        aliases/*) test -f ~/.config/osyx/zsh/"${1/\//-}.zsh" ;;
        */vscode) code --version ;;
        */brave) brave-browser --version ;;
        */chrome) google-chrome --version ;;
        */firefox) ~/.local/bin/firefox --version ;;
        */librewolf) librewolf --version ;;
        */tor-browser | */mullvad-browser | */audacity | */gimp | */krita | */kdenlive | */telegram)
            command -v "${1##*/}" || test -x ~/.local/bin/"${1##*/}"
            ;;
        */blender | */thunderbird) PATH="$HOME/.local/bin:$PATH" "${1##*/}" --version ;;
        */discord | */spotify) command -v "${1##*/}" ;;
        */signal) command -v signal-desktop ;;
        */obs-studio) obs --version ;;
        */libreoffice) libreoffice26.8 --version ;;
        */yt-dlp) ~/.local/bin/yt-dlp --version ;;
        */docker) sudo docker info >/dev/null ;;
        */dkr) dkr --help ;;
        */localsend) command -v localsend_app ;;
        */obsidian) command -v obsidian ;;
        */go) mise exec -- go version ;;
        */aws-cli) mise exec -- aws --version ;;
        *) mise exec -- "${1##*/}" --version ;;
    esac
}

failed=()
check() {
    local folder=$1 name before
    name=$(basename "$folder")
    before=$(leftovers)
    blocks install "$folder" &&
        works "${folder#"$opt_ins"/}" &&
        blocks install "$folder" | grep -Fx "$name already installed" &&
        blocks uninstall "$folder" &&
        blocks uninstall "$folder" | grep -Fx "$name not installed" &&
        diff <(printf '%s\n' "$before") <(leftovers)
}

for script in "$opt_ins"/*/*/install; do
    folder=$(dirname "$script")
    echo "::group::$folder"
    check "$folder" || failed+=("$folder")
    echo "::endgroup::"
done

if (( ${#failed[@]} )); then
    echo "::error::failed: ${failed[*]}"
    exit 1
fi
