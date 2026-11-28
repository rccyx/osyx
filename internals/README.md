# Internals

Private libraries used by OSYX. Python projects import `internals.tui` for terminal output.

## tui

```python
from internals.tui import Console, Row, State

ui = Console()
ui.heading("Hyprland")
ui.info("GCC · C++26")
ui.plan(
    "Build plan",
    {
        "Host dependencies": [
            Row("libxkbcommon", State.AVAILABLE),
            Row("wayland-scanner", State.AVAILABLE),
        ],
        "Source builds": [
            Row("hyprutils", State.PENDING),
            Row("Hyprland", State.PENDING),
        ],
    },
)
ui.summary("2 builds · 2 host dependencies")
```

Use `ui.success()`, `ui.warning()` and `ui.error()` for individual
messages. Output goes to stderr. Command data can still go to stdout.

### Progress

```python
with ui.progress("Building dependencies", total=len(dependencies)) as progress:
    for dependency in dependencies:
        progress.describe(dependency.name)
        build(dependency)
        progress.advance()

with ui.status("Compiling Hyprland"):
    build_hyprland()
```

Advance only after work completes. Indeterminate operations show a spinner
and elapsed time. A progress scope that exits before reaching its total reports
that it stopped. Exceptions propagate to the caller. Display cleanup happens
when the context exits.

The caller owns subprocesses, return codes and logs. Capture child output
while a progress display is active. Print the failing command and relevant
diagnostics with `ui.error()` after leaving the display. Use
`Console(plain=True)` for verbose subprocess passthrough.

`ui.confirm("Apply workstation?")` returns false without an interactive
stdin and stderr. The caller handles explicit consent such as `--yes`.

### Flavors

The library reads `~/.cache/theme.current` and resolves
`~/flavors/palettes/<flavor>.toml` when the console opens.

| Role | Palette field |
| --- | --- |
| Accent | `mako.border` |
| Foreground | `kitty.fg` |
| Success | `starship.success` |
| Error | `starship.error` |

Missing or invalid colors use terminal defaults. There is no separate theme
file. When provisioning runs as root, pass the target user's home:

```python
ui = Console(home=target_home)
```

Non-interactive terminals and CI receive plain output. Rich honors `NO_COLOR`.
Plain output is also available before Rich is installed.
