# wallpaper


```sh
j i wallpaper
```

```sh
wallpaper set ~/Pictures/wallpaper.jpg
wallpaper random
```

The gallery opens `$WALLPAPER_DIR` or `~/.wallpapers`. Hover, click, or use the arrow keys to select a square thumbnail and see the uncropped image. `Enter` applies it on all outputs. `/` filters names (like fzf or vim's /) and `r` rescans the directory.

The gallery reads JPEG, PNG, GIF and WebP. AVIF previews use ImageMagick's `magick` when an AVIF is encountered. Animated images use a still thumbnail and are passed to `swww` for playback.

Applying uses the installed `swww` client and a running `swww-daemon` in the current Wayland session, this is done in OSyx hyprland setup, if you're adopting this for something else, just make sure you spin up the daemons on start.
