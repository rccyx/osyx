# reminders

Persistent desktop reminders for OSyx. Schedule them from the shell, open the agenda when you want to see or change them.

```sh
reminders
reminders 8h45m "check the oven"
reminders 31m "meeting wth @xyz on calcom"
reminders 4m "call @xyz"
```

A delay is a whole number followed by `h` or `m`, or hours followed by minutes. Lowercase units, no spaces. `8h`, `45m`, `8h45m`, and `90m` work. Reminders must be less than 24 hours away. CLI takes whole minutes, up to `23h59m`. Agenda also takes seconds, up to `23:59:59`. Days, repeated units, bare numbers, negative values, and fractions get rejected. Quote messages that contain spaces.

Agenda groups pending reminders into Due, Today, Tomorrow, and Later. History shows completed ones. Overdue shows how long ago a still open reminder was due. Countdown and calendar labels use the current local clock. Displayed timestamp includes its UTC offset.

| Key | Action |
|---|---|
| ↑ / ↓ | Select a reminder |
| Enter | Toggle details for the selected reminder |
| n / e | Create / edit a reminder |
| s / d | Snooze / complete the selected reminder |
| Tab | Switch between agenda and history |
| q / Esc | Close the agenda, or Esc to close the current view |

New reminders open on the time wheels, Minutes selected, one minute set. Left and Right select Hours, Minutes, or Seconds. Down spins to the next number, Up to the previous. Each wheel wraps on its own. Type digits to set the selected wheel. A 500 ms pause commits the last two digits if they fit, otherwise the last digit. Arrow keys and Enter commit immediately. Backspace clears an uncommitted entry. Enter opens the message prompt, then Enter saves. Esc returns to the wheels from the message prompt. Esc on the wheels cancels. Snooze saves directly from the wheels. Editing the message alone keeps the scheduled time.

## Installation

From the cmd root:

```sh
just i reminders
```

Installs the binary, enables the systemd user service at login, starts it immediately. Reinstalling restarts the service with the new binary.

```sh
just u reminders
```

Stops and removes the service and binary. Database stays. 

The SQLite database is `$XDG_STATE_HOME/reminders/reminders.sqlite3`. Default state directory is `~/.local/state`.

Delete it manually if you want to.