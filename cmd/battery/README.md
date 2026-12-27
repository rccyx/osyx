# battery

Live battery dashboard.

```sh
just i battery
```

Shows charge, health, remaining time and the readings your hardware exposes. Capacity uses mAh when charge readings exist, otherwise Wh. Missing readings show `Unavailable`. Remaining time uses firmware values when available, otherwise an estimate from the current rate.

| Key | Action |
|---|---|
| Tab / arrows | Select battery |
| r | Refresh |
| ? | Toggle help |
| q / Ctrl+C | Quit |
| Esc | Close help or quit |
