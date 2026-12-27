# vlt

vlt is a Linux terminal file manager for GPG-encrypted files. It reads the recipient fingerprint from `$XDG_DATA_HOME/yx-secrets/.gpg-id` and stores files under `$XDG_DATA_HOME/yx-secrets/vault/`. The default data directory is `~/.local/share`. Run `vlt init` to create the storage directory and set up `.gpg-id`. If you have several usable keys, pick one from the prompt or pass its full fingerprint with `vlt init --recipient FINGERPRINT`. GPG Agent handles unlocking.

Run `vlt` (after installing with  just install vlt) or `cargo run -p vlt`. Use the arrows to browse and Tab to focus Actions. Space marks entries. Import, Export, and Move open a second pane. Navigate to the destination directory, then choose **Review transfer**. Mark import sources with Space, including when importing an entire folder. Esc cancels an import in progress. Import copies local files into vlt as encrypted `.gpg` files. Export copies decrypted files to the exact local paths shown in the review. Move reorganizes encrypted files inside vlt. Transfers refuse to overwrite existing destinations. Each imported or exported directory is staged before publication. For multiple selections, entries that completed before an error stay at their destinations.

## Editing

Open a UTF-8 text file or choose **New text file**. Neovim inherits the terminal background and uses an anonymous memory file. `:w` encrypts and verifies a changed buffer before replacing the ciphertext. `:wq` saves and returns to vlt. `:q!` discards edits since the last successful save. Save verification uses the cached GPG key. If the cache expires, unlock the key in another terminal and retry the write.

Neovim won't use your normal neovim extensions for security reasons, so it comes bare bones, but workable.
