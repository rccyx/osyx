# Hyprland configuration

`hyprland.lua` loads the shared desktop modules. Flavors generates
`theme.lua` from the palette and template for the active flavor.

| Shared module | User file under `~/.config/osyx/hypr/` |
| --- | --- |
| `input.lua` | `input.lua` for layouts and pointer settings |
| `keybinds.lua` | `keybinds.lua` for extra shortcuts |
| `startup.lua` | `startup.lua` for personal apps and workspace placement |

Each shared module loads its matching user file if it exists. The keyboard
starts with the layout in `/etc/default/keyboard`, which the installer sets.
Press Super+Space to switch between US QWERTY and French AZERTY.

Super and the top number row switch workspaces. Add Shift to move the
focused window. The bindings use the same physical positions in both
layouts, including the second key above Z on French AZERTY.

Volume and brightness repeat while held. The keyboard must emit the
corresponding XF86 media keys and the machine must expose an audio or
backlight device. Map hardware-specific keys in `hypr/keybinds.lua`.

F9 runs `shot full`. F10, Print, Sys_Req and Super+Shift+S run `shot region`.
Drag to select or press Escape to cancel. The command saves a PNG under
`~/Pictures/Screenshots/` and copies the image to the clipboard.
It uses grim, slurp and wl-copy.

## Desktop portals

`~/.config/xdg-desktop-portal/hyprland-portals.conf` routes screen sharing
requests to Hyprland and file pickers to GTK. Other requests try Hyprland
first, then GTK. This file selects backends. Applications still request
a session through the portal when you share a screen.

After editing a user file, run:

```sh
hyprctl reload
hyprctl configerrors
```

Put login commands inside a `hyprland.start` callback so they run at the
next session start. Reload applies config changes and refreshes the callback.
