# net

Wi-Fi browser and CLI for Linux.

```sh
j i net
```

TUI and a CLI, here are the CLI commands:

## Commands

```text
net
net status
net scan
net devices
net connect SSID
net connect SSID --hidden
net disconnect
net on
net off
net known
net forget SSID
net autoconnect SSID on
net autoconnect SSID off
net qr
```

## TUI

| Key | Action |
|---|---|
| Tab / ← / → | Switch Networks, Saved and Devices |
| ↑ / ↓ / j / k | Select a row |
| Enter | Connect on Networks or Saved |
| r | Scan |
| d | Disconnect the selected network on the current interface |
| p | Toggle Wi-Fi |
| h | Join a hidden network |
| c | Show the selected network’s Wi-Fi QR |
| a | Cycle Wi-Fi interfaces |
| t | Toggle saved-profile autoconnect |
| f | Review and permanently remove the selected saved profile |
| s | Refresh |
| Esc | Close a dialog, cancel an operation, return to Networks, or quit from Networks |
| q | Quit |