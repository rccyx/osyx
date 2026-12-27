# bt

Bluetooth device browser and controls.

```sh
j i bt
```

## TUI

```sh
bt
bt -i hci1
```

| Key | Action |
| --- | --- |
| Up / Down, j / k | Navigate |
| Tab, Left / Right | Switch Devices / Saved |
| Enter | Pair if needed and connect, or disconnect |
| r | Start / stop discovery |
| p | Toggle adapter power |
| a | Adapter settings |
| d | Disconnect |
| i | Read device information |
| e | Rename local alias |
| t | Toggle trust |
| b | Toggle block |
| f | Forget after confirmation |
| Esc | Cancel pairing/discovery or close dialog |
| q | Quit |

## CLI

```sh
bt adapters
bt status
bt scan --seconds 30
bt paired
bt info "MX Master"
bt pair "MX Master"
bt connect "MX Master"
bt disconnect "MX Master"
bt rename "MX Master" "Mouse"
bt trust "Mouse" on
bt block "Mouse"
bt unblock "Mouse"
bt forget "Mouse"
bt forget "Mouse" --yes
bt on
bt off
bt discoverable on
bt pairable off
bt -i hci1 status
```
