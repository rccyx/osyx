use super::fixture::{Fixture, ObjectBody};
use std::{
    error::Error,
    fs,
    io::Write,
    process::{Command, Output, Stdio},
};

type Outcome = Result<(), Box<dyn Error>>;

const THEME: &str = "[theme]
foreground = \"#fff0f2\"
accent = \"#ffb9bd\"
muted = \"#d9c5c8\"
success = \"#a6efb8\"
warning = \"#ffe09a\"
error = \"#ffa3a3\"
";

#[tokio::test]
#[ignore = "requires the Docker S3 test environment"]
async fn direct_commands_upload_and_download_a_whole_bucket()
-> Outcome {
    let fixture = Fixture::open().await?;
    let source = fixture.directory.path().join("video.txt");
    let destination = fixture.directory.path().join("download");
    fs::write(&source, "a video placeholder")?;
    _ok(_run(
        &[
            "upload".into(),
            source.display().to_string(),
            "--to".into(),
            fixture.location("archive/").uri(),
        ],
        "y\n",
    )?)?;
    let listing = _ok(_run(
        &["ls".into(), fixture.location("archive/").uri()],
        "",
    )?)?;
    assert!(listing.contains("archive/video.txt"));
    _ok(_run(
        &[
            "download".into(),
            fixture.location("").uri(),
            "--to".into(),
            destination.display().to_string(),
        ],
        "y\n",
    )?)?;
    assert_eq!(
        fs::read_to_string(
            destination
                .join(&fixture.bucket)
                .join("archive/video.txt")
        )?,
        "a video placeholder"
    );
    fixture.clean().await
}

#[tokio::test]
#[ignore = "requires the Docker S3 test environment"]
async fn wrong_cli_confirmation_keeps_bucket_contents() -> Outcome {
    let fixture = Fixture::open().await?;
    fixture
        .put(ObjectBody {
            key: "family.jpg",
            text: "family photo",
        })
        .await?;
    let output = _run(
        &["delete".into(), fixture.bucket.clone()],
        "wrong confirmation\n",
    )?;
    assert!(!output.status.success());
    assert_eq!(
        fixture.remote.objects(&fixture.location("")).await?.len(),
        1
    );
    fixture.clean().await
}

#[tokio::test]
#[ignore = "requires the Docker S3 test environment"]
async fn confirmed_cli_deletion_removes_nonempty_bucket() -> Outcome {
    let fixture = Fixture::open().await?;
    fixture
        .put(ObjectBody {
            key: "family.jpg",
            text: "family photo",
        })
        .await?;
    _ok(_run(
        &["delete".into(), fixture.bucket.clone()],
        &format!("DELETE BUCKET {}\n", fixture.bucket),
    )?)?;
    assert!(
        fixture
            .remote
            .client
            .head_bucket()
            .bucket(&fixture.bucket)
            .send()
            .await
            .is_err()
    );
    Ok(())
}

#[tokio::test]
#[ignore = "requires the Docker S3 test environment"]
async fn terminal_browser_opens_bucket_and_quits() -> Outcome {
    let fixture = Fixture::open().await?;
    let screen = _ok(_run(
        &["--bucket".into(), fixture.bucket.clone()],
        "q\n",
    )?)?;
    assert!(screen.contains("BUCKET"));
    fixture.clean().await
}

// script gives bucket a real terminal so its confirmations and TUI run,
// and the TUI needs the theme file every OSYX install writes
fn _run(
    args: &[String],
    input: &str,
) -> Result<Output, Box<dyn Error>> {
    let config = tempfile::tempdir()?;
    let theme = config.path().join("osyx/tui");
    fs::create_dir_all(&theme)?;
    fs::write(theme.join("theme.toml"), THEME)?;
    let binary = std::env::var("BUCKET_TEST_BINARY")
        .map_err(|_| "set BUCKET_TEST_BINARY")?;
    let command = std::iter::once(binary.as_str())
        .chain(args.iter().map(String::as_str))
        .map(|arg| format!("'{}'", arg.replace('\'', "'\\''")))
        .collect::<Vec<_>>()
        .join(" ");
    let mut child = Command::new("timeout")
        .args([
            "30s",
            "script",
            "--quiet",
            "--return",
            "--command",
            &format!("stty cols 100 rows 35; exec {command}"),
            "/dev/null",
        ])
        .env(
            "AWS_ENDPOINT_URL_S3",
            std::env::var("BUCKET_TEST_ENDPOINT")?,
        )
        .env("AWS_ACCESS_KEY_ID", "bucket-test")
        .env("AWS_SECRET_ACCESS_KEY", "bucket-test-local-only")
        .env("AWS_REGION", "us-east-1")
        .env("AWS_EC2_METADATA_DISABLED", "true")
        .env("TERM", "xterm-256color")
        .env("XDG_CONFIG_HOME", config.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    child
        .stdin
        .take()
        .ok_or("terminal input isn't open")?
        .write_all(input.as_bytes())?;
    Ok(child.wait_with_output()?)
}

fn _ok(output: Output) -> Result<String, Box<dyn Error>> {
    if !output.status.success() {
        return Err(format!(
            "bucket command failed: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(String::from_utf8(output.stdout)?)
}
