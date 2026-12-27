# gpgyx

OpenPGP file encryption, directory backups, and signatures. Uses your existing GnuPG keyring, trust configuration, agent, and Pinentry. Install with `just i gpgyx`.

| Key | Action |
|---|---|
| ↑↓ / j k | Move |
| Enter / → | Open a directory or inspect a file |
| Backspace / ← | Parent directory |
| `/` | Fuzzy-search paths under the current directory |
| Space | Mark or unmark |
| e / d | Encrypt / decrypt |
| i / v | Inspect encryption / view decrypted content |
| s / V | Sign / verify |
| h / K | Home / keyring |
| r / E | Refresh directory / show full last result |
| x | Cancel a running operation |
| ? / q | Help / quit |

## Direct commands

```sh
gpgyx keys list
gpgyx config default-key
gpgyx config default-key "$MY_FINGERPRINT" --yes

gpgyx encrypt --yes tests/ report.pdf notes.txt
gpgyx encrypt --yes --to "$FRIEND_FINGERPRINT" report.pdf
gpgyx encrypt --yes --passphrase notes.txt
gpgyx inspect notes.txt.gpg
gpgyx decrypt --yes tests.tar.gpg
gpgyx sign report.pdf
gpgyx verify report.pdf.sig report.pdf
```
