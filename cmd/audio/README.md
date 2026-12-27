# audio

Live audio mixer.

```sh
just i audio
```

TUI and a CLI.

Here's how it works (type `audio` in the terminal):

| Key | Action |
|---|---|
| Tab | Switch between outputs, inputs and applications |
| ↑↓ / j k | Select |
| ←→ / - + | Change volume by 5% |
| m | Toggle mute |
| Enter | Set default device or move an application |
| p / c | Select device port / card profile |
| v | Show details |
| t | Start or stop a microphone test |
| Space / x | Replay / discard recording |
| r / R | Refresh / restart audio services |
| ? | Help |
| q / Esc | Quit |

```sh
audio status
audio list
audio output 42 --move-streams
audio input 43
audio volume out:42 75
audio mute in:43
audio move play:12 42
audio restart
```
