# vm

`vm` boots an ISO into a GPU-accelerated window on your Wayland desktop.
It needs no root and no GUI manager, and you never touch libvirt XML.

```sh
vm create --name debian --iso ~/Downloads/debian-13.iso --cpu 4 --ram 8G --disk 40G
vm start --name debian
```

The second command opens a window running the Debian installer. After the
install, the same command boots the installed system.

## Contents

- [Why](#why)
- [Commands](#commands)
- [The window](#the-window)
- [Powering off](#powering-off)
- [Throwaway machines](#throwaway-machines)
- [Files](#files)
- [Isolation](#isolation)

## Why

I wanted VirtualBox's ease without VirtualBox's out-of-tree kernel modules
and slow software graphics. `vm` drives libvirt's per-user session daemon
through its C API, so the machine runs on QEMU and KVM at native speed. The
guest renders through virgl on the host GPU and draws into an SDL window
straight on Wayland. Every machine is a Q35 board with UEFI, secure boot
off, the host CPU passed through and a virtio disk.

There's no config file and no database. libvirt holds the definitions, and
`vm` tags each one it creates, so it never lists, stops or deletes a machine
that GNOME Boxes or virt-manager made in the same session.

## Commands

| Command | What it does |
| --- | --- |
| `vm create --name NAME --iso PATH --cpu N --ram SIZE --disk SIZE` | Imports the ISO, creates an empty disk and defines the machine. It doesn't boot it. |
| `vm start --name NAME` | Boots the machine and returns. The window stays open until the guest powers off. |
| `vm stop --name NAME` | Presses the guest's power button. The guest shuts down cleanly in its own time. |
| `vm kill --name NAME` | Cuts the power immediately, like pulling the plug. The guest gets no chance to save anything. The disk stays. |
| `vm list` | Shows every machine `vm` created, with its state, CPUs, RAM, disk size and whether it's persistent or ephemeral. |
| `vm delete --name NAME` | Removes a stopped machine with its disk and UEFI settings. The imported ISO stays. |
| `vm start --name NAME --iso PATH --cpu N --ram SIZE --disk SIZE --ephemeral` | Runs a [throwaway machine](#throwaway-machines). |

- **Names:** 1 to 64 characters of `a-z`, `0-9`, `-` and `_`. They can't start with `-` or `_`.
- **`--cpu`:** from 1 up to the host's core count.
- **Sizes:** a whole number of `M`, `G` or `T`, like `512M`, `8G` or `1T`. The disk is sparse, so `--disk 100G` only takes the space the guest actually writes.
- **Exit codes:** 0 for success, 1 for a failure, 2 for invalid arguments.

The disk boots before the ISO. While the disk is empty the installer
starts, and once something is installed the disk takes over, so the ISO
can stay attached.

## The window

Right Ctrl is the window's hotkey modifier.

| Keys | Action |
| --- | --- |
| Right Ctrl + G | Grab or release the keyboard and mouse |
| Right Ctrl + F | Toggle fullscreen |
| Right Ctrl + U | Restore the window to the guest's resolution |

The mouse is a USB tablet, so the pointer moves in and out of the window
without grabbing. Grab only matters when you want shortcuts like
Super+Enter to reach the guest instead of Hyprland.

The window's close button does nothing on purpose. Closing it would cut the
guest's power and could corrupt its disk.

## Powering off

Shut the guest down from inside, or run `vm stop --name NAME`. The window
closes when the guest powers off. The Debian installer and a hung guest
ignore the power button, so use `vm kill --name NAME` for those. A powered-off machine keeps everything on
its disk, and `vm start --name NAME` boots it again where you left it. Only
`vm delete` erases a persistent machine.

> [!IMPORTANT]
> `vm create` records `WAYLAND_DISPLAY` and `XDG_RUNTIME_DIR` in the
> machine's definition. If your compositor later comes up on a different
> Wayland socket, the window can't open until you delete and recreate the
> machine.

## Throwaway machines

`--ephemeral` builds a fresh machine from the flags, boots it and keeps `vm`
in the foreground. When the guest powers off, or you hit Ctrl+C in the
terminal, `vm` destroys the machine and wipes its disk. Nothing persists
between runs.

The machine is tied to `vm`'s libvirt connection, so it dies with `vm` even
after a `kill -9`. Files a crashed run leaves behind are removed by the
next ephemeral run.

## Files

| Path | Holds |
| --- | --- |
| `~/.local/share/osyx/vm/iso/` | Imported ISOs, read-only. Importing the same file again reuses the copy. A different file under an existing name is refused. |
| `~/.local/state/osyx/vm/NAME/` | `disk.qcow2` and the UEFI settings in `vars.fd` |
| `~/.local/state/osyx/vm/.ephemeral/NAME/` | A running throwaway machine |

`$XDG_DATA_HOME` and `$XDG_STATE_HOME` replace the `~/.local` prefixes when
they're set. Delete an ISO by hand once no machine boots from it.

## Isolation

Persistent machines get NAT networking through QEMU's user-mode stack. The
guest reaches the internet, and the host's own services at `10.0.2.2`.
Throwaway machines get no network at all. There's no shared clipboard, no
shared folder and no USB passthrough. QEMU runs as your user under
libvirt's seccomp sandbox.

`just i` in this directory installs `vm` to `~/.local/bin` and pulls in
QEMU, libvirt and OVMF through APT when they're missing. Your user needs
read and write access to `/dev/kvm`, which Debian grants to the `kvm` group.
