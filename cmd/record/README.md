# record

Wayland screen recorder.

Tired of screen recorders that suck?

Just run these commands:

```sh
record
record region
record --mic
record --desktop
record --mic --desktop
record region --mic --desktop --res=720
```

Same command starts it and stops it.

Second run finalizes the MP4. That's it.

Default is `~/recordings/recording-YYYY-MM-DD_HH-MM-SS.mp4`. Local time. Never overwrites.

Heights are 320, 480, 720, 1080, 2048. No flag means native size. Never upscales. Even dimensions for H.264.

```sh
j i record # run from cmd/
```

## Usage

First invocation starts the recording. Second identical command stops it and writes the file.

Worker holds an exclusive lock under `$XDG_RUNTIME_DIR/record` and listens on a Unix socket. Can't spam many recordings.

## Config

`~/.config/record/config.toml` (or `$XDG_CONFIG_HOME`):

```toml
output_dir = "~/Videos/recordings"
```

Absolute paths or paths starting with `~/` work. `~` alone is home.

## Region

`record region` shows a frozen preview of the chosen output. Drag to select. Escape or right-click cancels.

Selection maps back into the captured frame. Cross-output regions get rejected.

## Audio

`--mic` opens a terminal picker for a microphone. `--desktop` opens one for an output monitor source. Both flags mean output first, then mic.

Type to filter, arrows to move, Enter to select, Escape cancels the whole thing. Muted devices are marked. Second invocation skips the pickers.

Capture runs independent of encoding and mixes on the recording clock. Late or silent source contributes silence. Queues stay bounded. Stale samples get dropped.


