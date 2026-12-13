# Hyprland configuration

`hyprland.lua` loads the shared desktop modules. Flavors generates
`theme.lua` from the palette and template for the active flavor.

| Shared module | User file under `~/.config/osyx/hypr/` |
| --- | --- |
| `input.lua` | `input.lua` for layouts and pointer settings |
| `keybinds.lua` | `keybinds.lua` for extra shortcuts |
| `startup.lua` | `startup.lua` for personal apps and workspace placement |

Each shared module loads its matching user file if it exists. Press
Super+Space to switch between US QWERTY and French AZERTY.

Super and the top number row switch workspaces. Add Shift to move the
focused window. The bindings use the same physical positions in both
layouts, including the second key above Z on French AZERTY.

Volume and brightness repeat while held. The keyboard must emit the
corresponding XF86 media keys and the machine must expose an audio or
backlight device. Map hardware-specific keys in `hypr/keybinds.lua`.

Run `./provisioning/main apply screenshots` from the repository root to
install the screenshot commands and their dependencies. F9 captures the
full screen. F10 or Print captures a region.

After editing a user file, run:

```sh
hyprctl reload
hyprctl configerrors
```

Put login commands inside a `hyprland.start` callback so they run at the
next session start. Reload applies config changes and refreshes the callback.
