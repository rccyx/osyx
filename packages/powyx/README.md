# powyx

Fullscreen power menu for Hyprland on Wayland. C++23 handles application logic and Qt Quick/QML renders the original interface, including the RectangularGlow and ColorOverlay shader effects. The original SVGs and QML are embedded as Qt resources in the executable.

## Install

Debian Trixie:

```sh
./package/install
powyx
```

The installer checks APT dependencies, builds the release preset and installs `~/.local/bin/powyx`. It preserves the existing configuration. Run it as your desktop user, not with sudo.

For another Linux distribution, provide `clang++` with C++23 and a standard library with `std::expected`, CMake 3.25+, Ninja, Qt 6 Quick/QML, Qt Quick Controls and Templates, Qt SVG image plugin, Qt 5 Compatibility Graphical Effects, Qt Wayland and toml++ headers:

```sh
./package/install --no-install-deps
```

The native executable hosts its own QML engine. No qml runner, generated shell launcher or separate UI/icon installation is needed. The program defaults to the Wayland Qt platform. Use the normal Qt Quick graphics backend (not the software backend) for shader effects.

Use Plus Jakarta Sans from the OSYX font setup or [thyx](https://github.com/rccyx/thyx). Keep your existing Hyprland blur settings. The native window title and application name are `powyx`; if your compositor rule matched the former QML runner by class, update that match for the native executable.

## Usage

```sh
powyx
powyx task -- cmake --build --preset release
```

The same four power buttons share three modes. Now is selected on a fresh menu;
when an action is armed, the menu instead restores that action and its mode.

### Now

Click Lock or Suspend to execute immediately. Reboot and Shutdown keep the
original second-click confirmation. Escape closes the menu without affecting a pending action. Clicking the
backdrop does nothing.

### Schedule

1. Select **Schedule** to slide open the duration picker.
2. Scroll, drag or click the Hours, Minutes and Seconds wheels. Minutes start
   focused. Click or scroll a column to focus it; use up/down, type one or two
   digits, or move between columns with left/right. The focused or hovered
   column brightens its selected digits; there is no selection box or band.
3. Use **5m**, **15m**, **30m** or **1h** for a quick duration. The initial
   duration is 00:05:00; valid delays are 00:00:01 through 23:59:59.
4. Click the desired power button. Confirm Reboot or Shutdown with a second click.

A transient systemd user calendar timer runs independently of the menu.
On reopening, the selected button is illuminated and the countdown is visible.
A working systemd user manager is required. The timer uses a UTC deadline
calculated from the relative duration, with one-second timer accuracy.
It does not wake a sleeping machine; an elapsed timer can run on resume.

### After task

Register a foreground command from the terminal:

```sh
powyx task -- cmake --build --preset release
powyx task -- cargo build --release
powyx task -- rsync -av source/ destination/
```

Open powyx and choose **After task**. The scrollable list shows only running
commands, their live elapsed time and green Running status. The newest command
is selected by default; click a different row to select it instead. Choose
**Succeeds** (exit status 0) or **Fails** (nonzero exit or a crash observed by
the supervisor). Selecting a row or outcome does not arm an action. Click Lock,
Suspend, Reboot or Shutdown to arm it; destructive actions still require
confirmation.

Only the selected task can consume the plan. On completion it disappears from
the list, and the chosen action executes only if its outcome matches. No task
history or task termination controls are shown. If the supervisor itself
disappears, its orphaned plan is cleared without executing anything.

The supervisor forwards standard input, output and error, preserves the argument
list, working directory and environment, and returns the command's normal exit status
when no action is executed (1 on a crash). Only foreground processes explicitly launched through
`powyx task --` are registered. A shell pipeline written outside of powyx is
not one supervised task. To supervise a complete pipeline, explicitly run your
own shell with its appropriate failure handling:

```sh
powyx task -- bash -o pipefail -c 'command1 | command2'
```

This is optional user-supplied shell syntax; powyx itself never interprets a
shell command or depends on a shell for execution.

### Pending actions and cancellation

Only one power action may be armed. Reopening the menu restores the selected
mode and illuminated action. A schedule shows a live, read-only countdown with
Cancel beside it, instead of the editable wheels. After task shows the selected
command and locked outcome, with Cancel beside the outcome choices. The other
power buttons and modes remain locked until the plan is cancelled or consumed.
Schedule and After task share the same pending slot; neither can replace or
queue behind the other. Registering additional tasks does not arm them.
Cancel invalidates the plan without terminating its task.
The equivalent terminal command is:

```sh
powyx cancel
```

Cancellation cannot retract a power command already claimed for execution.
Jobs and timers are per-user runtime state, not persistent jobs across reboot.
Action commands are loaded from the current configuration at execution time.

## Configuration

`$XDG_CONFIG_HOME/osyx/powyx/` (defaults to `~/.config/osyx/powyx/`) holds two files. The installer creates any that are missing and never overwrites existing ones.

`config.toml` holds the power actions:

```toml
[actions]
lock = "hyprlock"
suspend = "systemctl suspend"
reboot = "systemctl reboot"
shutdown = "systemctl poweroff"
```

`theme.toml` holds the appearance. OSYX flavors generates it, and the open menu re-reads it every 250 ms:

```toml
[theme]
confirm = "#E7BE5B"
```

Each action is an executable followed by arguments. Double quotes group arguments containing spaces, using Qt's `QProcess::splitCommand` syntax. TOML strings must escape embedded double quotes.

```toml
lock = "hyprlock --config \"/home/user/.config/hypr/my lock.conf\""
```

Actions execute directly through `execv`. Shell expansion, aliases, pipes, redirection, command substitution and compound commands are not interpreted. If a custom action needs shell logic, put it in a separate executable and configure its path.

Both files, their action keys and the confirmation color are validated before opening the menu. Malformed configuration exits with a diagnostic. The application never uses sudo.

## Behavior

- Lock and Suspend execute on the first click.
- Reboot and Shutdown require a second click within 3.5 seconds.
- Selecting another destructive action clears the previous confirmation.
- Escape dismisses the menu; clicks on the backdrop are ignored.
- Only one menu can open per user session. The instance lock is released after the window closes and before the selected executable runs.
- The executable inherits the selected action's exit status.
- QML owns rendering, wheel and dropdown motion, and original entry, hover and exit animations. C++ owns confirmation, validation, duration, task registration, active plans, elapsed time, configuration, locking and execution.

## Architecture

```text
src/
├── app/                 application and CLI dispatch
├── config/              TOML loading and validation
├── jobs/                task registration, plan store, systemd timer
├── model/               power action definitions and confirmation
├── platform/            direct process execution and instance lock
└── ui/
    ├── controller.*     C++ properties, invokables and UI state
    ├── deferred.*       duration, task and pending plan state
    ├── components/      action row, mode bar, wheels and task panels
    ├── primitives/      glass, button, tinted icon, label, animated dropdown
    ├── effects/         original backdrop and shader effects
    └── tokens/          colors, spacing, type, animation and effect values
```

The UI is embedded in the executable as Qt resources. The original SVG action
icons are unchanged. The original action-button RectangularGlow and ColorOverlay
shaders run on the Qt Quick scene graph; no custom C++ painting is involved.

The C++ store uses `$XDG_RUNTIME_DIR/powyx-jobs/`. Each registered task owns a
unique ID, a JSON descriptor and a lifetime lock. `plan.json` holds a single
pending action with either a deadline or a task ID and outcome. Updates use QSaveFile and
are serialized by a state lock. Timer callbacks and task completions claim the
matching plan under that lock before executing; mismatched outcomes, cancelled or repeated
callbacks do nothing. Stale task registrations are ignored and orphaned task
plans are cleared on refresh.

Only package setup and the developer recipes use shell. Normal UI, task and
timer dispatch run through compiled C++ (QProcess/direct exec), with no
polling shell scripts or separate QML launcher.

## Development

```sh
./package/install --dev
just b
just r
just check
just s
```

`just` forwards to the package scripts. You can also run `./package/build` and `bash package/dev.sh check` directly.

| Recipe | Operation |
| --- | --- |
| `just b` | release build with Clang |
| `just t` | CTest suite, including offscreen Qt Quick interaction tests |
| `just f` | clang-format and qmlformat |
| `just fc` | formatting gate |
| `just l` | clang-tidy, qmllint, cppcheck, line limits and module boundaries |
| `just sc` | shellcheck |
| `just s` | ASan and UBSan test builds |
| `just i` | install |
| `just u` | uninstall |

The test suite never calls the real power commands. The offscreen tests check native QML loading, original icon resources, hover and exit state, wheel presets and input, task selection and restoration, and both matching and
nonmatching task outcomes, including mutual exclusion when a schedule and an
after-task plan compete for the same slot. They use the software backend and do not validate GPU shader pixels or Hyprland blur. A real desktop session with a systemd user manager is required to verify the end-to-end calendar timer and compositor integration.

## Upgrade and uninstall

Replace the old `packages/powyx` directory with this project. The original QML design is already included in the new source tree.

The installer replaces the previous launcher and retains the TOML file. The old QML installation under `$XDG_DATA_HOME/powyx` (normally `~/.local/share/powyx`) is no longer read. If upgrading, run the old package's uninstall before replacing its source directory to remove those obsolete assets.

```sh
./package/uninstall
```

Uninstall cancels any pending power action before removing the installed binary. User configuration and APT dependencies are retained.
