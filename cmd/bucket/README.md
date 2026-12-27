# bucket

Browse S3 or R2 next to your local files. Mark what you want, review the destination, then upload or download. Whole directories work too btw.

```sh
cargo run -p bucket
just i bucket
bucket
```

Uses your existing AWS credential configuration. Select a profile with `--profile NAME` or `AWS_PROFILE`.

Credentials are read from `~/.aws/credentials` & profile regions from `~/.aws/config`. Existing default credentials work with bare `bucket`. Named profiles work with `bucket --profile personal`. Secrets don't need to be exported in your shell.

For example, `~/.aws/credentials`:

```ini
[personal]
aws_access_key_id = YOUR_ACCESS_KEY
aws_secret_access_key = YOUR_SECRET_KEY

[r2]
aws_access_key_id = YOUR_R2_ACCESS_KEY
aws_secret_access_key = YOUR_R2_SECRET_KEY
```

And `~/.aws/config`:

```ini
[profile personal]
region = eu-west-1

[profile r2]
region = auto
```

Use the actual AWS region for your profile. AWS buckets in other regions are detected automatically from the bucket listing.

A named profile supplies both its credentials and its configured region. An explicit `--region REGION` overrides the profile region.

Run R2 using its saved credentials:

```sh
bucket --profile r2 --endpoint https://ACCOUNT_ID.r2.cloudflarestorage.com
```

R2 and explicitly configured custom endpoints keep their endpoint and region rather than using AWS bucket discovery.

`--endpoint` overrides the endpoint. `AWS_ENDPOINT_URL` also works. Unset endpoint overrides when switching back to AWS. Profiles use the SDK's credential chain. This command doesn't keep a separate credential store.

`bucket --bucket NAME` opens a bucket directly when your credentials cannot list all buckets.

| Key | Action |
|---|---|
| Tab | Switch pane |
| ↑↓ / j k | Navigate |
| Enter / → | Open directory or show object details |
| Backspace / ← | Parent directory |
| Space | Mark or unmark |
| u / d | Review upload / download |
| D | Download the entire open bucket, including from inside a prefix |
| Delete | Review remote deletion, or delete a bucket at the bucket list |
| m / B | Create remote folder / private bucket |
| i | Object details or bucket access settings |
| e | Show the full last status or error |
| / | Filter the current listing, empty clears it |
| g | Edit location, an empty remote location returns to buckets |
| r / n | Refresh / fetch another remote page |
| PgUp / PgDn | Scroll an open review or details popup |
| x | Cancel transfers |
| ? | Help |
| q / Ctrl+C | Quit, active transfers are cancelled and cleaned up first |
| Esc | Close popup or quit |

To download a whole bucket, select it in the bucket list and press `d`. Space can mark several buckets before `d`. From anywhere inside an open bucket, press `D` to download all of it. The destination is the current local directory in the left pane, with a subdirectory named after each bucket. This includes root-level files, nested prefixes and empty folders. Empty buckets create an empty local directory.

Or you can do:

```sh
bucket download s3://my-bucket/ --to ./restore
```

Direct commands:

```sh
bucket ls
bucket ls s3://archive/videos/
bucket upload ./video.mp4 ./notes --to s3://archive/backups/
bucket download s3://archive/backups/notes/ --to ./restore
bucket info s3://archive/videos/video.mp4
bucket mkdir s3://archive/new-folder/
bucket create my-new-bucket
bucket rm s3://archive/old-folder/
bucket delete my-old-bucket
```
