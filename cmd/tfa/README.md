# tfa

Terminal authenticator, no more Google Authenticator "oh my phone got lost in the south pole" problems.

Basically, you get your 2fa secret gen keys. Store them locally, at `$XDG_DATA_HOME/yx-secrets/tfa (you won't do it manually ofc), just type tfa in your terminal, paste the setup code, then when you want to use 2FA, launch tfa, tap the app name, copy, paste.
Secrets are encrypted as gpg files, decrypted only in RAM to run the TOTP algo to get the code. Then back again.

yx-secrets has a daemon that watches for changes to be pushed to a remote git repo. So whenever you add or remove a secret, it auto pushes to remote.

All you have to do is to create a remote github/gitlab, etc repository and add it's remote here, and have a gpg key that you don't lose.

Codes follow RFC 6238 with HMAC-SHA1, a 30 second step and 6 digits.

```sh
just i tfa
```

Initialize from the TUI or pass a full encryption-capable secret-key fingerprint:

```sh
tfa init --recipient FULL_FINGERPRINT
tfa list
```

If yx-secrets is already initialized, you won't need to re-init.

Account names are visible while locked. Enter unlocks the selected account, and Enter again copies its code. Codes use SHA-1, six digits and a 30-second period. Adding or changing a secret accepts Base32 with spaces or hyphens.


| Key | Action |
|---|---|
| ↑↓ / j k | Select account |
| Enter | Unlock selected account, then copy its code |
| y | Copy code |
| l | Lock |
| a / e | Add account / replace secret |
| d | Remove account with confirmation |
| / | Search account names |
| i | Initialize store |
| ? | Help |
| q / Esc | Quit |

