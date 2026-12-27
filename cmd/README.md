# bin

One Cargo workspace for the Rust CLIs/TUIs in this directory.

This is not super unique to osyx specifically, but it works out the box, if you want to take a tool from here and adopt it to your own distro, you can. Read deps below.

This workspace is independent of `apps/` and `packages/`.

From this directory:

```sh
cargo fmt --all
cargo check --workspace
cargo test --workspace
cargo run -p vpn
```

Want to run a specific package?

```sh
cargo run -p <PACKAGE_NAME>
```

You can run justfile commands for a specific package:


```sh
j f <PACKAGE_NAME> # format
j l <PACKAGE_NAME> # lint
j b <PACKAGE_NAME> # build
j i <PACKAGE_NAME> # install
j u <PACKAGE_NAME> # uninstall
```

Or

```sh
cargo run -p command --bin cpd -- command/src
cargo run -p command --bin cpw
cargo run -p bucket
cargo run -p disk
```

Inside a CLI directory, Cargo selects that package:

```sh
cd vpn
cargo run
cargo test
cargo clippy
```

`cargo fmt --all` formats every workspace member from either location. The shared Justfile is also available from CLI directories; Just finds it in the parent directory and runs recipes from the workspace root.

| Command | Action |
|---|---|
| `just setup` | Install native build and test dependencies on Debian |
| `just f` | Format all workspace members |
| `just fmt` / `just fmt record` | Check Rust formatting for the workspace or one crate |
| `just deps` | Check the dependency policy in `deny.toml` |
| `just l` / `just l record` | Run Clippy with warnings treated as errors |
| `just tu` / `just tu record` | Run the Cargo test suite for the workspace or one crate |
| `just b` / `just b record` | Build all members or one crate in release mode |
| `just ck` | Run `fmt`, `deps`, `l`, `tu` and `b` locally in order |
| `just ti` | Run bucket integration tests against an isolated S3 server in Docker |
| `just i` / `just i vpn` | Build and install all workspace binaries or one package in `/usr/local/bin` |
| `just u` / `just u vpn` | Remove all current workspace binaries or one package's binaries |


You can do

```sh
just i          # install all workspace binaries
just u          # uninstall all current workspace binaries
just i vpn      # install one package
just u command  # remove cpd, cpw and rmw
```
