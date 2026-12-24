# OSYX system

`controls/` contains `efficiency` and `focus`. The user services live in
`services/`. All of them use the root CMake configuration, formatting rules
and justfile.

Run `just i` in this directory to install everything, or inside one component
to install it alone. `just u` removes the same selection. Run both as your
normal user. APT asks for sudo only when packages are missing.

The installer enables user units and restarts changed services. Unchanged
services keep running. Independent components still install if another fails.
Commands live in `~/.local/bin`. Service binaries live in
`~/.local/libexec/osyx` except for `secrets-sync`, which also runs as a command.
Removal leaves your settings and Debian packages in place.

## Notifications

Confirmations last three seconds. Warnings last five. Only low battery,
low disk space, extreme CPU temperature and a possible VPN bypass stay on
screen. You can dismiss them. Recovery clears them automatically.

| Service | When it speaks |
| --- | --- |
| battery | Power lost for 3 seconds or restored for 1 second. A 50% reminder expires. At 20%, 15%, 10%, 5% and 1% each lower threshold replaces the previous warning. |
| heat | CPU package at 80°C for 10 seconds. At 95°C for 10 seconds the warning stays until 10 seconds below 90°C. The ordinary warning rearms after 10 seconds below 75°C. |
| disk | Free space at 15% (20 GB at most), 7.5% (10 GB at most) and 10% (2 GB at most), checked every 5 seconds on writable local partitions and `/tmp`. The first two are skipped under 4 GB. Under 5% of files left counts as the last level. One warning shows the worst disk. A dismissed level stays quiet until free space doubles past it. The last level rearms after a minute with a quarter more room. |
| pressure | Samples every 5 seconds. CPU usage ≥98% or CPU stalls ≥50% for a minute. Available RAM ≤5% or memory stalls ≥10% for 30 seconds. Each alert rearms after a healthy minute. |
| network | Internet and WireGuard changes, stalled traffic and routes that leave a previously used tunnel. Public TCP checks use port 443 every 10 seconds while connected. |
| audio | Default input or output changes. |
| usb | Peripheral connections and removals. |
| secrets-sync | Sync failures and rejected files in the encrypted yx-secrets store. Repeated rejections stay quiet until the reason changes or the file is fixed. |

## Controls

`focus` and `efficiency` each accept `on`, `off`, `toggle` and `status`.
Only `status` prints a value, either `true` or `false`. Exit codes are 0 for
success, 1 for an operational failure and 2 for invalid arguments.

Focus uses Mako's `focus` mode. The Mako configuration
hides incoming popups and expires them immediately. Other Mako modes stay
active. When Focus ends, only unresolved persistent warnings can return.

Efficiency selects power saver through power-profiles-daemon. Turning it off
restores the previous profile saved in `$XDG_RUNTIME_DIR/osyx-efficiency`,
or selects balanced if another tool enabled power saver. The battery service
restores a saved profile once when charging reaches 80%. A manual override
afterward lasts until the next charge cycle.

## Settings and checks

Settings are optional. Use one `key=value` per line in
`~/.config/osyx/services/<name>.conf` or the equivalent under `$XDG_CONFIG_HOME`.
For example, `probe_enabled=false` in `network.conf` disables background checks.
Use `systemctl --user kill -s HUP network.service` to reload that service.
[settings.c](common/settings.c) lists the keys and defaults.

Use `just setup` for development dependencies, `just ck` for formatting,
static analysis, CTest and a Release build, `just s` for ASan and UBSan,
and `just ti` to verify installation in a temporary home.
