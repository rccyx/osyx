# le

Load dotenv values into the current shell.

Install with `just i le` and add the matching setup to your shell startup file.

| Shell | Setup |
|---|---|
| Zsh | `source <(command le --shell-init zsh)` |
| Bash | `source <(command le --shell-init bash)` |
| Dash | Generate with `command le --shell-init sh > le.sh`, then add `. /path/to/le.sh` |
| Fish | `command le --shell-init fish \| source` |

Open a new shell and run:

```sh
le # interactive
# or 
le config/.env
```

Bare `le` searches from the Git root or current directory. Use `/` to filter, Space to mark files in load order, Tab to switch panes, and `v` to reveal or hide the focused value. Enter loads the preview. The last marked file wins. The right pane identifies the winning file and labels existing exports that will change.
