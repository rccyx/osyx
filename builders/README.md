# Builders

Compile GCC and the Hyprland stack on Debian Trixie. Run these commands from the OSYX repository root as your normal user with sudo access. Run `just install-python-deps` to use the shared environment for the builder CLI. For `apply` and `destroy`, install the [runtime prerequisites for Debian Python](/provisioning/README.md#bootstrap) so the privileged installer can use them.

```sh
python3 -m builders plan gcc
python3 -m builders apply gcc --yes
python3 -m builders doctor gcc

python3 -m builders plan hypr
python3 -m builders apply hypr --yes
python3 -m builders doctor hypr
```

GCC is installed into `/usr/local/lib/gccyx`, with compiler symlinks in `/usr/local/bin`. Hyprland uses a GNU compiler that passes the C++26 feature probe. Its applications and libraries go into `/usr/local`. If the Debian versions of the required native libraries are insufficient, their pinned replacements are installed into `/usr/local/lib/hypr-builder`, not over Debian files.

The manifest inside each builder records source revisions, archive checksums, build arguments and APT packages. GCC uses a verified release archive. Hyprland components use Git commits. Fallback Git dependencies use the original pinned release tags. Debian packages use the distribution's package versions.

`apply` installs missing APT dependencies, builds as the normal user and stages the results before installing them as root. It reuses completed builds when their inputs and artifact checksums match. Receipts under `/var/lib/osyx-builders` record every installed file, including symlinks and hashes. Existing unowned files or modified managed files cause a conflict rather than being overwritten.

`plan` describes the build without installing anything. `doctor` checks receipts, compilers, library linkage and the Hyprland session entry. In the absence of the prerequisites, apply GCC first.

```sh
python3 -m builders destroy hypr --yes
python3 -m builders destroy gcc --yes
```

Destroy Hyprland before GCC. Destroy removes only the builder-owned files and the invoking user's builder cache. APT packages and seatd configuration are retained because they may be used by other tools. There is no migration of files installed by earlier builders.

Builds are cached in `${XDG_CACHE_HOME:-$HOME/.cache}/osyx-builders`. Set `BUILDER_JOBS=4` to limit parallel compilation. Failed compilation can be resumed with the same apply command.
