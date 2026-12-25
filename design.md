# OSyx handoff

For the next agent. Written 2026-12-25. Git ignores this file, never commit it. Read this and the two skills it names, then ask before opening more files.

## What OSyx is

A Debian 13 distro with Hyprland, for x86 and ARM. The ISO in `boot/installer` clones this repo from `dev`, then `provisioning/bootstrap` installs everything block by block. A push to `dev` is enough for provisioning fixes, no new ISO.

| Folder | What it holds |
| --- | --- |
| `boot/` | boot screen and the Calamares installer |
| `provisioning/` | one block per thing installed, listed in `provisioning/blocks.py` |
| `builders/` | compiles GCC and Hyprland from source |
| `system/` | small C services and controls |
| `apps/` | the C++ apps, the focus right now |
| `packages/` | submodules, each its own repo |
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

- `provisioning/debian-date`: the day every Debian package comes from. Bootstrap, the apps and CI all read it. A machine with newer updates than that day can refuse to install until it moves.
- `apps/orch/packages.deb` is production, `dev-packages.deb` is development, `apps/apps/<app>/packages.deb` is the app's own.
- `apps/orch/packages.git`: `ryx`, by commit. The pin is behind its main branch.
- `apps/orch/dev-packages.tar`: mold 3.0.0 by checksum, x86 and ARM. Debian's 2.37 can't link what GCC 16 builds, and GCC 16 is what's on this machine. Only the test presets use mold.

### Clock

A Kitty clock, timer and stopwatch. `app/` runs the window (`app.cpp`, `loop.cpp`) and the background worker (`worker.cpp`). `model/` is pure state. `storage/` is SQLite behind `Store`, `Session` and `Database`. `terminal/` speaks Kitty's graphics and keyboard protocols. `theme/` reads `theme.toml`. `ui/` draws with Cairo and Pango.

Two systemd user units start `clock --internal-worker`, which rings timers that end while the window is closed. Inside the OSyx installer there's no session, so install only enables them.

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

OSyx owns the desktop: Hyprland, Mako, Kitty, the shell, the login, the boot screen and the OSyx apps. Everything else belongs to the user. They get a good setup out of the box, and they can change or delete any of it. Nobody installs OSyx except from the ISO, so the ISO is what has to feel finished.

Anything outside the desktop plugs in from `~/.config/osyx`, never by editing OSyx.

### Theme hooks

`~/.config/osyx/theming/` has two folders, `flavors/` and `hooks/`. `docs/themes.md` explains all of it.

`hooks/` holds one executable per app. After a flavor changes the desktop, each one runs with the flavor's name and folder. Two ship: `nvim`, and `vscode`, which stays on Atom One Dark. A hook gets 5 seconds, and one that fails only prints a warning. A flavor never brings a hook.

### Still to build, one at a time

1. **Installer:** move `boot/installer/packages/app` to `apps/apps/installer`. It's Qt and QML like the launcher, so the two can share design code. The ISO part stays in `boot/`. A fresh install also has to run `themes cinnabar` in full before the user sees anything. Today provisioning only runs `init`, which writes the config files and runs the hooks, but doesn't set the wallpaper or pick the login.
2. **Opt-in apps:** a fresh OSyx comes with Chromium and what the system needs, nothing else. These become opt-ins: Google Chrome, Firefox, LibreWolf, Brave, Mullvad, Tor, Tor Browser, LocalSend, Spotify, Discord, Telegram, Docker, Go, Java, Bun, pnpm, Node. Rust is needed by the wallpaper and lookas blocks, so it can't leave until those ship as binaries.
3. **Your own installers:** a folder in `~/.config/osyx/provisioning/<name>/` works exactly like one in `provisioning/`, with the same install and uninstall.
4. **VS Code:** ships with Atom One Dark and a stable set of extensions, taken from the user's own.
5. **Obsidian:** opens on `~/vault`, already looking good, with its extensions.

## Next

1. Push, then read what CI says. The new workflow, the linter and the sanitizers haven't run on any of this code yet. Expect include warnings from clang-tidy.
2. A provisioning block for clock and launcher, so a fresh OSyx installs them. Not started.
3. The next apps: ctrlyx, powyx, clipyx, cmd. Check each for keys, personal paths and names first, git history included.
4. A real VM test in CI: build the ISO, plug in the cached GCC and Hyprland, install, reboot, log in. Proposed, never answered.
5. Move `ryx` to its latest commit, as its own step.
6. Add `.lua`, `.zsh`, `.sh`, `.js` and `.ts` to `internals/line_limits.py`, and run it on the whole repo in CI. Offered, never answered.
7. Before a release: clone from `main` again instead of `dev`, and try a real laptop.

An old VM install failed in Hyprland's build because `XDG_RUNTIME_DIR` was missing. `provisioning/engine/builder.py` sets it now, but no full install has run since.
