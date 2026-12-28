# fp

Manage the fingerprints that fprintd stores for your account on the selected reader.

```sh
fp
fp status
```

## Enroll and verify

On the Fingers screen, `○` means empty, `◇` means queued, and `●` means enrolled.

- **One finger.** Select an empty finger and press `Enter`. On a press sensor, touch and lift the same finger as prompted until enrollment completes.
- **Several fingers.** Select each empty finger and press `Space` to add it to the queue. Press `Space` again to remove it. Press `Enter` to enroll the queued fingers in the order you added them. Follow the finger name on screen before switching. `Esc` cancels the current scan and stops the queue. Completed enrollments stay saved.

Each successful enrollment adds a print for that account. You can keep your index enrolled and add your middle finger. Use `v` to test one selected print at a time. On a press reader, `a` can match any enrolled finger for your account, and one match completes the check. With a swipe reader, follow the finger named by fprintd. The reader limits how many prints it can hold, and it refuses a finger that is already saved, even under another account. `fp` then lists what is saved and for whom.

| Key | Action |
|---|---|
| `←` / `→`, `h` / `l`, click | Select a finger |
| `Space` | Add or remove the selected empty finger from the queue |
| `Enter` | Enroll the queue, or the selected empty finger when the queue is empty |
| `v` / `a` | Verify the selected print / ask the reader to verify any enrolled print |
| `Backspace` / `Delete` | Review removal of the selected enrolled print. `Enter` confirms |
| `[` / `]` | Select the previous / next reader |
| `r` | Refresh readers and enrolled prints |
| `Tab` | Switch between Fingers and Authentication |
| `Esc` | Cancel a scan or removal review, return from Authentication, or quit from Fingers |
| `q` / `Ctrl+C` | Quit after reader cleanup |
