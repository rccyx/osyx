copy_clipboard() {
  local backend=${CLIP_BACKEND:-}
  if [[ -z $backend ]]; then
    if [[ -n ${WAYLAND_DISPLAY:-} || ${XDG_SESSION_TYPE:-} == wayland ]] && (( $+commands[wl-copy] )); then
      backend=wl
    elif [[ -n ${DISPLAY:-} ]] && (( $+commands[xclip] )); then
      backend=xclip
    elif [[ -n ${DISPLAY:-} ]] && (( $+commands[xsel] )); then
      backend=xsel
    else
      backend=osc52
    fi
  fi
  case $backend in
    wl|wayland) wl-copy ;;
    x|x11|xclip) xclip -selection clipboard ;;
    xsel) xsel --clipboard --input ;;
    kitty) kitty +kitten clipboard ;;
    osc52)
      local encoded
      local limit=$((1024 * 1024))
      encoded=$(head -c $((limit + 1)) | base64 -w0)
      local unpadded=${encoded%%=*}
      if (( $#unpadded * 6 / 8 > limit )); then
        print -u2 'OSC52 payload exceeds 1 MiB'
        return 1
      fi
      if [[ -n ${TMUX:-} ]]; then
        printf '\033Ptmux;\033\033]52;c;%s\007\033\\' "$encoded"
      else
        printf '\033]52;c;%s\007' "$encoded"
      fi
      ;;
    *) print -u2 "unknown clipboard backend: $backend"; return 1 ;;
  esac
}
