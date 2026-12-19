# syncer

Run `just i` in this directory to install the command. Run `syncer` to refresh
one text file per installed manager in `~/synced-packages/`.

APT lists manually installed packages with versions. Cargo, Rustup, npm, pnpm,
Bun, Nix, system pip, pipx and uv use their own listings.

If a manager disappears, syncer removes its old list. If a command fails,
syncer keeps its previous list, reports the error and finishes the others.
