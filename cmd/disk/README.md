# disk

Read-only disk usage browser and drive health dashboard.

```sh
disk            # start at home
disk /          # start at the filesystem root
disk ~/projects
```

The browser sorts directories by size while [Dua CLI](https://github.com/byron/dua-cli) scans in the background.


Enter or Right opens a directory, Left goes back. The capacity bar shows the filesystem's total.

| Key | Action |
|---|---|
| `↑` / `↓`, `j` / `k` | Select an entry |
| `Enter` / `→` | Open directory |
| `Backspace` / `←` | Parent directory |
| `Tab` | Focus browser or scrollable details |
| `/` | Fuzzy search discovered paths |
| `l` | Top 1,000 discovered files under the current directory. Enter jumps to the file’s parent |
| `a` | Allocated or apparent sizes |
| `m` | Choose a mounted filesystem |
| `g` | Open a directory by path |
| `r` | Rescan current directory and refresh drive readings |
| `x` | Cancel scanning and keep partial results |
| `i` | Full drive and SMART details |
| `h` | Authorize read-only SMART access through sudo |
| `[` / `]` | Select a backing drive |
| `e` | Recent errors and unreadable paths |
| `?` | Help |
| `q` / `Ctrl+C` | Quit |

