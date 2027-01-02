# secrets

Creates `~/.local/share/yx-secrets` and can move everything in it to another GPG key, with its whole Git history. `vlt`, `tfa` and `vpn` keep their files there.

Install it with `just i secrets` from `cmd/`. The first time, create the vault:

```sh
secrets init
```

If a usable GPG key is already on the machine, that key is used. Several keys get a list to pick from. If there is no key, one is made. GPG asks for its password through `warden-gpg`. The folder becomes a Git repository. A remote can be added later. To switch keys later:

```sh
secrets migrate FINGERPRINT
```

Both keys have to be on this machine with their secret half, and everything in the folder has to be committed.

It opens every version of every file with the old key and encrypts it with the new one, in memory. You get the same commits, with the same messages, authors and dates. A signed commit loses its signature, because it was for the old commit. Nothing changes until every file came back the same, then the new history replaces the old one in one go. The old one stays in a branch called `old-` and the ID of the old key, so keep that key if you want to open it.

While it runs `.gpg-id` is gone from the folder, so `vlt`, `tfa` and `vpn` can't save anything there. Close `vlt` first, one that's already open can still move or delete files, and then nothing gets switched. Ctrl+C puts it back. If the power goes out, run the same command again.

If your branch has a remote, it shows the two pushes and asks. The old history goes first, then the new one replaces the branch. It won't replace commits it has never seen. `--yes` pushes without asking:

```sh
secrets migrate FINGERPRINT --yes
```

Every other machine with a copy of this repository needs the new key and a fresh clone.
