# vpn

The way this works is basically there's no vendor app you need to install. Instead of dealing with desktop GUIs that break, just like Proton's questionable GUI, clicking connect on this and that,

WireGuard pipes the entire machine's traffic through the tunnel automatically across every app you run.

So you only need Wireguard config files for this.

For example, with Proton VPN (even free), go to https://account.proton.me/u/1/vpn, open Wireguard here https://account.proton.me/u/1/vpn/WireGuard, and download a WireGuard configuration from a country, or just copy it. 

The same concept applies to any other provider. Get yourself any WireGuard configuration and paste it in here.

Wireguard files look like this:

```
[Interface]
# The client's private key (keep this secret)
PrivateKey = cClientPrivateKeyBase64StringHere=
# The client's IP address inside the VPN tunnel
Address = 10.0.0.2/24
# DNS server to use while connected (prevents DNS leaks)
DNS = 1.1.1.1

[Peer]
# The server's public key
PublicKey = sServerPublicKeyBase64StringHere=
# Optional: Extra layer of symmetric encryption
PresharedKey = pPresharedKeyBase64StringHere=
# The server's public IP address (or domain) and WireGuard port
Endpoint = 203.0.113.10:51820
# Route ALL traffic (IPv4 and IPv6) through the server
AllowedIPs = 0.0.0.0/0, ::/0
# Keeps the NAT connection alive behind routers/firewalls
PersistentKeepalive = 25
```

Run `vpn`, paste the WireGuard configuration as-is, and give it a name. Take a config for Abu Dhabi, done. Take one for Paris, call it `paris` or `france`, maybe by city or whatever works. I personally go by city, like LA, or Miami, so I know the exact location right away. If you download a France config and it turns out to be in Marseille, rename it to `marseille` instead of a generic France, or delete any config you don't want.

## Setup and requirements

Profiles are GPG encrypted in `$XDG_DATA_HOME/yx-secrets/vpn`, which defaults to `~/.local/share/yx-secrets/vpn`. The GPG recipient is in `yx-secrets/.gpg-id` and is shared with `tfa` and `vlt`, so if either already set it up, `vpn` works without `vpn init`. A profile saved as `<name>.conf.gpg` is the same profile as `<name>.gpg` and shows up once as `<name>`. When both exist, `<name>.gpg` is used, and removing or renaming the profile drops both.

yx-secrets is a package that has a daemon checking for gpg encrypted files with that fingerprint, if any change, it pushes them to remote.

So you only init the repo once, OSyx already provisions the daemon, have a look at osyx/system/services/yx-secrets for the code.

Encrypted at rest, as a matter of fact, all the time. Only decrypted in RAM.

`wg-quick` sets up the tunnel. You need a rig with WireGuard support, `gpg`, `sudo`, `wireguard-tools`, and `/run` mounted as tmpfs. Configs with DNS also need a working `resolvconf`.

If you use OSys, again, this all comes in ready.

From root, run:

```sh
cargo run -p vpn # run it
just i vpn  # install it
```

This is a TUI and a CLI, you most likely will only be using the TUI. But here's the CLI:

## Commands

```sh
vpn init --recipient FULL_FINGERPRINT
vpn add bucharest --file ./bucharest.conf
vpn list
vpn on bucharest
vpn status
vpn off
vpn rename bucharest constanta
vpn remove constanta
```

## TUI controls

| Key | Action |
| --- | --- |
| ↑↓ / j k | Select profile or scroll details |
| Tab | Switch pane |
| Enter | Connect or switch profile |
| d | Disconnect |
| s | Authenticate and refresh status |
| v | Decrypt and inspect profile metadata |
| a | Add profile from a path or pasted config |
| R | Rename profile |
| r | Remove profile |
| i | Initialize storage |
| PageUp / PageDown | Scroll activity and errors |
| Home | Reset scrolling |
| q / Esc / Ctrl+C | Quit, or cancel an open form with Esc |

Status refreshes every 5 seconds. A failed refresh marks the previous reading stale and pauses polling until `s` retries.

## Uninstall

```sh
vpn off
just u vpn
```

## Notifs

There's also a daemon, that checks if the VPN connection is off/disrupted, you'll get notified when the connection is up or down.