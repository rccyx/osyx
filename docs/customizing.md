# Make it yours

OSyx comes set up the way I use it. None of it is sacred. Everything I expect people to change sits in one folder, `~/.config/osyx`, and that folder belongs to whoever owns the machine.

## Three kinds of things

| Kind | Example | Where it lives | Whose it is |
| --- | --- | --- | --- |
| Built in | `extract`, Hyprland, kitty, clock | `provisioning/` in the repo, installed with the system | Mine |
| Defaults | shell aliases, startup apps, extra shortcuts | `~/.config/osyx`, already active | Yours, I only filled it in |
| Examples | Docker, Brave, the power aliases | `~/.config/osyx/provisioning/blocks`, not installed | Yours to install, change or delete |

Something is built in when everybody needs it. `extract` is a good one. Everybody unpacks an archive once in a while, and I've never met anyone who remembers the flags for tar. So `extract file` just works.

Something is a default when it comes down to taste. I like `v` for Neovim and `gll` for the last commit. Somebody else won't, so those are one file away from being gone.

Something is an example when plenty of people will never want it. Docker is one. It's there to use, or to copy when making another block.

Installing never writes over a file that's already there, so a changed default stays changed.

## Where to change what

Everything here is under `~/.config/osyx/`.

| File | What it does |
| --- | --- |
| `zsh/aliases.zsh` | Short names like `c`, `v`, `j` and `bb` |
| `zsh/git.zsh` | `gll`, `gllc`, `sll`, `sllc` |
| `zsh/env.zsh` | Environment variables |
| `git/user.conf` | Name, email and commit signing |
| `git/aliases.conf` | Git's own aliases |
| `hypr/startup.lua` | What opens at login, and on which workspace |
| `hypr/keybinds.lua` | Extra shortcuts |
| `hypr/input.lua` | Keyboard, mouse and touchpad |
| `launcher/config.toml` | The apps in the launcher |
| `theming/flavors/` | Personal flavors |
| `theming/hooks/` | Programs that run after a flavor changes |
| `provisioning/blocks/` | Personal blocks and my examples |

The `hypr` files load after the shared settings, so they win.

## Aliases

zsh loads every `.zsh` file in `~/.config/osyx/zsh`, by name. Two ways to change an alias:

- Edit the line in `aliases.zsh` or `git.zsh`, or delete it.
- Make a new file, like `zsh/mine.zsh`. It loads after mine, so the same name in there wins.

```bash
alias v="code"
alias gs="git status"
```

A separate file is better for Git ones. `blocks uninstall` on the `git` block deletes `zsh/git.zsh` and `git/aliases.conf`. It never touches `git/user.conf`.

There are more aliases in the examples, for power, the clipboard, GitHub and a few tools. Nothing installs those on its own:

```bash
blocks install ~/.config/osyx/provisioning/blocks/aliases/power
```

## What opens at login

`hypr/startup.lua` decides. Out of the box:

| Workspace | What's on it |
| --- | --- |
| 1 | The launcher |
| 2 | Four terminals: `plate`, `clock`, `tmux` and an empty one |
| 3 | Chromium |

The terminals are one line, and each entry is the command a terminal starts with:

```lua
for _, command in ipairs({ "plate", "clock", "tmux", "" }) do
```

This swaps the clock for a system monitor and drops the empty one:

```lua
for _, command in ipairs({ "plate", "btop", "tmux" }) do
```

If the file is deleted, OSyx opens nothing at login.

## Flavors

The flavors in `~/flavors/themes` are the main set, and nearly all of them are named after stones. `~/.config/osyx/theming/flavors` has a few that don't fit it, like `samurai` and `versailles`. They're there to show that a flavor can be anything.

To change one of the main ones, copy its folder into `~/.config/osyx/theming/flavors` and edit the copy. The copy wins.

## Hooks

A hook makes another program follow the flavor. OSyx comes with two. `nvim` picks a Neovim colorscheme for each flavor, and `vscode` keeps the editor on Atom One Dark no matter what, because that's what I like. Both are plain scripts, so change the names in them or delete them.

[themes.md](themes.md) covers flavors and hooks in full, and [blocks.md](blocks.md) covers blocks.
