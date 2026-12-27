# usb

USB hardware inspection, storage management, file transfers, and disk imaging TUI. 

```sh
just i usb
```

## TUI

Run `usb` for two tabs.

- **Storage**: physical USB drives, filesystem volumes, mount state, usage, capacity, serial number, label, UUID, partition table, and device details.
- **Devices**: USB hardware including hubs, keyboards, mice, cameras, audio interfaces, and storage. Inspect the device class, VID:PID, interface drivers, USB version, negotiated link speed, power state and port topology.

| Key | Action |
| --- | --- |
| ↑ / ↓, j / k | Navigate |
| Tab / ← / → | Switch tabs |
| Enter | Open storage actions |
| b | Browse a filesystem volume |
| m | Mount a volume |
| u | Unmount a volume |
| e | Safely eject the selected drive |
| t | Toggle list / topology in Devices |
| / | Search |
| Esc | Close a popup or clear search |
| q | Quit |

Enter on a drive offers flash, backup, prepare and eject. Enter on a volume offers browse, mount or unmount, read-only mount, and format where applicable. Selecting an operation is not the same as confirming a destructive write. Flash, format and prepare require typing the exact device basename before Enter confirms.

## File browser

Select a volume and press b. If unmounted, it is mounted first. The USB pane is focused by default.

| Key | Action |
| --- | --- |
| Tab | Switch local / USB pane |
| Enter / → | Open directory |
| Backspace / ← | Parent directory |
| ↑ / ↓, j / k | Navigate |
| Space | Toggle a source entry |
| x | Clear marks |
| c / F5 | Choose copy destination |
| m / F6 | Choose move destination |
| d / Delete | Review permanent deletion of all marks |
| n | Create a folder |
| r | Rename a single entry |
| Ctrl+r | Refresh |
| Esc / q | Return |

## CLI

```sh
usb                           # TUI
usb devices                   # hardware, no UDisks2 required
usb tree                      # USB topology
usb watch                     # print hardware arrival/removal events
usb info 2-1.3                # USB port/device ID
usb list                      # USB storage and volumes
usb info /dev/sdb1            # storage volume details
usb mount /dev/sdb1
usb mount /dev/sdb1 --readonly
usb browse /dev/sdb1
usb unmount /dev/sdb1
usb eject /dev/sdb
usb flash linux.iso /dev/sdb
usb backup /dev/sdb drive.img
usb format /dev/sdb1 --fs exfat --label STORAGE
usb prepare /dev/sdb --table gpt --fs fat32 --label STORAGE
```
