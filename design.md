# OSyx handoff

For the next agent. Written 2026-12-25. Git ignores this file, never commit it. Read this and the two skills it names, then ask before opening more files.

## What OSyx is

A Debian 13 distro with Hyprland, for x86 and ARM. The ISO in `boot/iso` carries the commit it was built from, copies it to `~/osyx`, then runs `provisioning/base/essentials/install`, `packages/blocks/install` and `blocks install provisioning`. A push to `dev` is enough for provisioning fixes, no new ISO.

| Folder | What it holds |
| --- | --- |
| `boot/` | boot screen, startup and the ISO build |
| `provisioning/` | one folder per thing installed, see Blocks |
| `packages/blocks/` | the `blocks` command, one shell script that installs itself like any block |
| `builders/` | compiles GCC and Hyprland from source |
| `system/` | small C services and controls |
| `apps/` | the C++ apps, the focus right now |
| `packages/` | submodules, each its own repo, and `blocks` |
| `home/`, `brand/`, `internals/` | dotfiles, branding, repo-wide checks |

## Rules that never bend

- The user commits everything. Never commit, stage or touch the git index.
- Never run a linter (`just lint`, clang-tidy, qmllint, ruff, mypy, shellcheck) unless told to.
- Sanitizers are CI's job, never on this machine.
- Builds and tests only once the edits are done, one at a time, on half of the free CPU and memory. Other Claude sessions often build here too.
- sudo means stop and hand over the command.
- Say what's next and wait for a yes. One step, one yes. No extras nobody asked for: no crons, no update checks, no new dependencies.
- No comments in code, that's C++, QML, Python and justfiles. Reasons belong only in CMake, config, CI and package lists. Pinned versions get their date.
- No READMEs, a website comes later.
- Never write security code. Don't touch the compile logic in `builders/` or the installer's keyboard page.
- `~/.config/osyx` here is the user's private repo. Read only, unless they ask for a change in it.
- Before rewriting anything of theirs, read the original and list what would change.
- Everything is pinned. "It works on my machine" is the worst sin.
- Plain short answers. No semicolons, no em or en dashes.
- Load the `standards` skill and all of its `base/` before writing code. For C++ also `libraries/ryx.md`.

## apps/

    apps/
      justfile            only calls each app's justfile
      CMakeLists.txt      add_app(), compiler rules, one app per build with -DAPP
      CMakePresets.json   release, test, asan, ubsan
      cmake/              warnings, hardening, sanitizers, ryx and toml++
      orch/               typed Python: packages, build, test, lint
      .deps/              downloads, ignored by git
      apps/clock/
      apps/launcher/

About 17 apps will live in `apps/apps/`. Each owns its `justfile`, `CMakeLists.txt`, `packages.deb`, `package/`, `config/`, `src/` and `tests/`.

### Commands

Run them in an app's folder, or in `apps/` for every app. From `apps/`, `just apps/clock/test` runs one.

| Command | Alias | Does |
| --- | --- | --- |
| `install` | `i` | what a user runs: packages, build, install. No mold, no ccache |
| `install-dev` | `id` | the same, plus mold, ccache, linters and the clangd link |
| `uninstall` | `u` | removes all of it, `~/.config/osyx/<app>` stays |
| `build` | `b` | release build into `build/release/<app>` |
| `run` | `r` | builds, then runs it |
| `test` | `t` | every test |
| `sanitizers` | `s` | ASan, then UBSan |
| `lint` | `l` | line limit, cppcheck, qmllint, clang-tidy |
| `format`, `format-check` | `f`, `fc` | clang-format and qmlformat |

Launcher also has `preview-icons`, which shows whatever is in `icons/` in the browser.

`just install` replaces the launcher and clock the user runs daily, so don't run it here to test. Test `package/install.py` with a throwaway `HOME` and a fake `systemctl`.

### How an app installs

| What | Where | On uninstall |
| --- | --- | --- |
| binary | `~/.local/bin/<app>` | removed |
| files the app ships, like launcher's icons | `~/.local/share/osyx/<app>` | removed |
| state, like clock's timers | `~/.local/state/osyx/<app>` | removed |
| settings, theme, the user's own icons | `~/.config/osyx/<app>` | stays, it's private |

`package/install.py` and `package/uninstall.py` are small typed Python, never shell. A second install prints `already installed`. A user's icon beats a shipped one with the same name.

### Pins

- `provisioning/debian-date`: the day the apps' Debian packages come from, and CI's clang. Blocks don't read it, each one pins its own day. A machine with newer updates than that day can refuse to install until it moves.
- `apps/orch/packages.deb` is production, `dev-packages.deb` is development, `apps/apps/<app>/packages.deb` is the app's own.
- `apps/orch/packages.git`: `ryx`, by commit, for every app and the installer. The pin is behind its main branch.
- `apps/orch/dev-packages.tar`: mold 3.0.0 by checksum, x86 and ARM. Debian's 2.37 can't link what GCC 16 builds, and GCC 16 is what's on this machine. Only the test presets use mold.

### Clock

A Kitty clock, timer and stopwatch. `app/` runs the window (`app.cpp`, `loop.cpp`) and the background worker (`worker.cpp`). `model/` is pure state. `storage/` is SQLite behind `Store`, `Session` and `Database`. `terminal/` speaks Kitty's graphics and keyboard protocols. `theme/` reads `theme.toml`. `ui/` draws with Cairo and Pango.

Two systemd user units start `clock --internal-worker`, which rings timers that end while the window is closed. Inside the OSyx installer there's no session, so install only enables them.

### Installer

Plugins and QML screens that Calamares loads, so there's no `main.cpp`, no `add_app`, no `just install` and no block. It builds through the same `CMakeLists.txt`, presets, ryx and `orch` as the other apps, but keeps exceptions and RTTI because Calamares needs them. Its own `cmake/` finds Calamares, compiles its disk code, and makes the branding and the preview. `just setup` builds the pinned Calamares and links `compile_commands.json`, `just app` shows the screens. The ISO is `just iso` in `boot/iso`.

Shared code sits in small libraries that don't need Calamares, so tests can use them:

- `process` runs a program and says whether it didn't start, crashed or refused, and cleans its output into lines.
- `network` talks to NetworkManager: `online()`, `scan()`, `join()` as a ryx chain, and `Monitor`, which follows the connection. The Wi-Fi screen and the install steps both use it.
- `retry` has the pauses between tries of a step that needs the internet.
- `placement` decides which disk, how much of it, and whether that can be installed on.
- `work.hpp` starts an async ryx task from Qt. Dropping it stops the task and the program it waits for.

`disk`, `stage` and `wifi` are the Calamares plugins on top. `just test` and `just sanitizers` work like in the other apps, and the network tests use a fake `nmcli`.

Its screens use `apps/design`. `ui/design/primitives` only keeps what belongs to the installer, like `Page` and `Finder`, and the keyboard page imports from there.

### Design system

`apps/design` is a QML module, `import design`. `tokens/` has the colors, glass effects, sizes, motion and fonts, `components/` has `Glass`, `Tile`, `Action`, `Field` and `Label`. An app sets `Colors.palette` once from its own theme and everything follows. Layout sizes of one app stay in that app. The launcher sets `bright: true` for its stronger edges. The launcher compiles the module in, the installer ships it in `calamares/qml/design`.

### Names and releases

- It's called a release, never a drop.
- Nothing public mentions Debian or the build tools. Checks say `iso / build OSyx Melville <date> (x86_64)`, `release / @<repo owner> approve (production)` and `release / push OSyx Melville <date>`.
- The full name is `OSyx Melville 2026.12.26`. `brand/CODENAME` changes only when the Debian base does. The date is the commit's, `brand/version` prints it. Nobody bumps a number.
- `main` builds both ISOs on every merge that isn't only docs and keeps them 30 days. Once `mergeable` is green, `release` waits for the user. Approving pushes those same files, nothing builds again. One release a day, the last one wins.
- `docs/customizing.md` explains built in, defaults and examples, keep it in step with `home/.config/osyx`.
- `docs/releases.md` explains all of this to users, keep it in step.
- `production` exists, the user is its only reviewer and only `main` can use it. Never delete it, GitHub would make a new one without a reviewer and every merge would release.

### Launcher

A fullscreen Qt Quick launcher for Hyprland. `config/` parses the catalog and theme, `catalog` searches and pages, `icons` finds and tints SVGs, `workspace` is what the QML in `ui/` talks to, `process` starts programs, `app` ties it together and maps failures to `sysexits` codes.

### Code shape

- A folder is a module and its entry is the header with the same name, like `storage/storage.hpp`. Other modules include only that one.
- File names never start with `_`. Private functions do.
- Errors go through `ryx`. An operation owns its tag and message once, and callers nest it with an untagged `.next()`. `clock/src/app/diagnostic.hpp` turns any finished chain into one printable failure.
- Limits: 350 lines a file, 83 columns, 60 lines a function, 2 arguments.

### Tests

`tests/model/timer.cpp` becomes the test `clock.model.timer` by itself. Each function checks one behavior and its name says what's guaranteed, with no `_` in front. `tests/harness/` holds `check()`. Integration tests are in `tests/integration/`.

### CI

`.github/workflows/on-workflow-call-apps.yml` has one job per app, on one line, like `system`. It installs on a bare Debian 13, installs again, uninstalls, then runs `install-dev`, formatting, lint, tests, sanitizers and a clang build. A new app goes in its `matrix.app` list. The user doesn't want jobs split into more lines.

## Extending it

People get a free, open source, good looking and fast Linux, and nobody is forced to keep any of it. They can strip it to the bone or build on top. Nobody installs OSyx except from the ISO, so the ISO is what has to feel finished.

User number 6,000 never opens a pull request to add their own app. They plug it in from `~/.config/osyx`, without editing OSyx. It's the same idea as flavors: ours ship in the repo, theirs sit in their config.

### Two homes, don't mix them up

- `home/` in this repo is what we ship. Provisioning copies it to a person's real home when OSyx installs, and never overwrites a file that's already there. No app reads the repo's copy.
- `~/` is the real home of whoever uses the machine. On this machine that's the user's own setup, and `~/.config/osyx` is their private repo.

All the work below happens in this repo. The user's own home comes later, don't use it as the example and don't sync it unless they ask.

### Blocks

The user's design. The folders are the system, and `blocks` only runs them.

- A block is a folder with an executable `install` and `uninstall`, named exactly that, in any language. Both are safe to run twice.
- A folder without them is a group, nested as deep as it needs to be.
- `blocks install base` runs every `install` under `base/`, `blocks uninstall base/audio` takes one off, and `blocks install .` does everything. It takes any folder and knows nothing else, no list and no receipts. Without it, `./install` by hand does the same.
- A group can have a plain text `order` file, one name a line. The user writes it. Whatever it doesn't list runs after, by name. Uninstall goes backwards.
- It stops at the first block that fails. It never asks "are you sure".
- A block that needs another one runs its `install` directly, like Hyprland with `../gcc/install`. Blocks never check on each other beyond that.
- Every block pins itself, there's no global date. Debian packages come from the day written in the block, with apt's `APT::Snapshot`. Moving one block's day moves only that block, but two blocks that share a package share its version, because a machine has one of each.
- thyx and asryx aren't pinned, on purpose. thyx installs the newest commit on `dev`, asryx the newest on `main`, and running `install` again updates them.
- Simple blocks are shell, complex ones Python.
- A block holds everything it needs: settings, extensions, images. Settings are plain files, never text inside Python. `uninstall` takes the settings out too, but leaves a file the person changed and says so.
- Everything can come off, `base/` too. It's their machine.
- No symlinks for anything we install. `packages/blocks` is a block too, and its `install` copies the command to `~/.local/bin`.

The same convention lives in two places:

| | In this repo | On a person's machine |
| --- | --- | --- |
| Ours, installed by default | `provisioning/` | `~/osyx/provisioning/` |
| Opt-ins, and whatever they add | `home/.config/osyx/provisioning/blocks/` | `~/.config/osyx/provisioning/blocks/` |

Where `provisioning/` is going, in install order:

    base/        essentials system networking audio fonts branding build-tools home
    runtimes/    node rust
    desktop/     gcc hyprland tools screenshot appearance sddm thyx wallpaper
    terminal/    zsh starship kitty tmux yazi lsd extract tools
    editor/      neovim codium
    builtins/    clock launcher plate asryx lookas
    apps/        chromium

The opt-ins get copied with the rest of `home/`, and none of them installs by itself. The ISO never installs or mentions them. They're examples: someone reads `gh`, copies the folder and makes their own. Expect people to have hundreds in there.

    aliases/     git clipboard power settings tools
    apps/        brave localsend obsidian
    editor/      vscode
    runtimes/    bun go pnpm
    tools/       btop docker gh

They're plain shell and never use anything from `~/osyx`, because it can be gone. `opt-ins-test.sh` runs every one of them in CI. Later Google Chrome, Spotify, Telegram, Discord and Firefox.

**Docs to write:** `docs/blocks.md`, for users. What a block is, the `blocks` command, `order`, where theirs go, that ours in there are examples and come off or get deleted freely, and how to make one, with `gh` as the walkthrough.

### Theme hooks

`~/.config/osyx/theming/` has two folders, `flavors/` and `hooks/`. `docs/themes.md` explains all of it.

`hooks/` holds one executable per app. After a flavor changes the desktop, each one runs with the flavor's name and folder. Two ship: `nvim`, and `vscode`, which stays on Atom One Dark. A hook gets 5 seconds, and one that fails only prints a warning. A flavor never brings a hook.

### Still to build, one at a time

1. **Installer:** it's in `apps/apps/installer` now, `boot/iso` builds the ISO from it. A fresh install also has to run `themes cinnabar` in full before the user sees anything. Today provisioning only runs `init`, which writes the config files and runs the hooks, but doesn't set the wallpaper or pick the login.
2. **What ships:** only open source apps. Chromium, VSCodium, and OSyx's own clock, launcher and Plate in `builtins/`, which has to work, while `apps/` is allowed to fail. Rust stays for wallpaper and lookas, Node stays for Neovim's completion.
3. **Blocks.** The old installer is deleted, there's no backwards compatibility and `dev` is allowed to be broken meanwhile. The user commits.
   - Every block is written, built in and examples, and `docs/blocks.md` explains them. None of it has run yet, CI is next.
   - Blocks don't check whether somebody changed a config. Install copies what's missing, uninstall deletes the program's config. Only `~/.config/osyx` and GPG keys stay.
   - `home/` only holds flavors and `~/.config/osyx`. Everything else lives in its block, under that block's own `home/`.
   - `terminal/git` holds the Git settings and aliases, loaded from `~/.config/git/config` so a person's own `~/.gitconfig` wins.
   - The ISO carries the commit it was built from in `/opt/osyx`, and the installer copies it to `~/osyx`. No clone and no branch name anywhere. `origin` points at GitHub, so `git pull` follows the branch the ISO came from. Only committed work gets in.
   - `.github/scripts/provisioning-test.sh` tests all of it but gcc and Hyprland, those are in the builders workflow.

   Found on the way:
   - Every block with a `packages` file becomes one Debian package, like `osyx-terminal`, that depends on the list. Purging one of them with `--autoremove`, which is the user's `u` alias, removes the bundle and can take the others with it. Marking the listed packages as manual should fix it, not tried yet.
   - Code that runs before `~/osyx` exists on a machine can't count on it, and someone can delete that folder. Uninstalling one of ours then needs a fresh clone. What got installed is written in `/var/lib/osyx`.
4. **First login:** done in `home/.config/osyx/hypr/startup.lua`, not seen on a real login yet. The launcher on workspace 1, three terminals on 2 (Plate, the clock and tmux), Chromium on 3.
5. **VSCodium:** Atom One Dark and a stable set of extensions, taken from the user's own. It installs from the archive, because its `.deb` adds Microsoft's apt repository.

## Next

1. Push, then read what CI says. The new workflow, the linter and the sanitizers haven't run on any of this code yet. Expect include warnings from clang-tidy.
2. `provisioning/builtins/` installs clock, launcher and Plate on a fresh OSyx. Each block only calls the app's own `just install`, never change an app to fit its block. Not run in CI yet.
3. The next apps: ctrlyx, powyx, clipyx, cmd. Check each for keys, personal paths and names first, git history included.
4. A real VM test in CI: build the ISO, plug in the cached GCC and Hyprland, install, reboot, log in. Proposed, never answered.
5. Move `ryx` to its latest commit, as its own step.
6. Add `.lua`, `.zsh`, `.sh`, `.js` and `.ts` to `internals/line_limits.py`, and run it on the whole repo in CI. Offered, never answered.
7. Before a release: try a real laptop.

An old VM install failed in Hyprland's build because `XDG_RUNTIME_DIR` was missing. `desktop/hyprland/install` sets it now, but no full install has run since.
