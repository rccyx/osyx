# proc

Lightweight Linux process manager. Shows where CPU time and physical memory are going, lets you inspect the processes responsible, and control them from the terminal.

It's like BTOP but a bit more lightweight, basically only what you need for a quick inspection.

## Installation

```sh
just i proc
```

Run `proc` from an interactive terminal. No configuration. `proc --help` for the CLI entry point.

## Controls

| Key | Action |
| --- | --- |
| Up / Down | Select process or scroll details |
| Number then Up / Down | Jump that many process rows (e.g. `55` then Down) |
| Page Up / Page Down | Move ten rows |
| Home / End | Jump to first / last process |
| Enter | Inspect selected process |
| c | Return to flat list, highest CPU first |
| m | Return to flat list, highest resident RAM first |
| / | Search by case-insensitive process-name subsequence or PID |
| t | Toggle process tree |
| u | Toggle own / all processes |
| Space | Mark or unmark selected process |
| x | Clear marks |
| k | Request graceful termination (SIGTERM) |
| K | Force kill (SIGKILL) |
| p | Pause (SIGSTOP) |
| r | Resume (SIGCONT) |
| Esc | Back, clear search, cancel search edit or cancel confirmation |
| q / Ctrl+C | Quit (Ctrl+C also exits search and confirmations) |
