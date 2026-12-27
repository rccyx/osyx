use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::Path,
    process::{Command, Output, Stdio},
};
use tempfile::TempDir;

pub type Outcome = Result<(), Box<dyn std::error::Error>>;

pub type Checked<T> = Result<T, Box<dyn std::error::Error>>;

pub struct Fixture {
    _temporary: TempDir,
}

// the browser refuses to start without a theme, so every fixture has one
const THEME: &str = r##"[theme]
foreground = "#fff0f2"
accent = "#ffb9bd"
muted = "#d9c5c8"
success = "#a6efb8"
warning = "#ffe09a"
error = "#ffa3a3"
"##;

pub fn failure(output: Output, message: &str) -> Outcome {
    let stderr = String::from_utf8(output.stderr)?;
    if output.status.success() || !stderr.contains(message) {
        return Err(
            format!("expected {message:?} in: {stderr}").into()
        );
    }
    Ok(())
}

pub fn success(output: Output) -> Checked<Output> {
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into());
    }
    Ok(output)
}

impl Fixture {
    pub fn new() -> Checked<Self> {
        let temporary = tempfile::tempdir()?;
        let root = temporary.path();
        fs::create_dir(root.join("keys"))?;
        fs::set_permissions(
            root.join("keys"),
            fs::Permissions::from_mode(0o700),
        )?;
        fs::write(
            root.join("passphrase"),
            "integration passphrase\n",
        )?;
        let theme = root.join("config/osyx/tui");
        fs::create_dir_all(&theme)?;
        fs::write(theme.join("theme.toml"), THEME)?;
        Ok(Self {
            _temporary: temporary,
        })
    }

    pub fn path(&self) -> &Path {
        self._temporary.path()
    }

    pub fn command(&self, program: &str) -> Command {
        let mut command = Command::new(program);
        command
            .current_dir(self.path())
            .env("GNUPGHOME", self.path().join("keys"))
            .env("XDG_CONFIG_HOME", self.path().join("config"))
            .env_remove("GPG_TTY");
        command
    }

    pub fn gpgyx(&self, args: &[&str]) -> Checked<Output> {
        Ok(self
            .command(env!("CARGO_BIN_EXE_gpgyx"))
            .args(args)
            .output()?)
    }

    pub fn symmetric(&self, args: &[&str]) -> Checked<Output> {
        Ok(self
            .command("bash")
            .args([
                "-c",
                "exec 3<passphrase; exec \"$@\" --passphrase-fd 3",
                "gpgyx",
                env!("CARGO_BIN_EXE_gpgyx"),
            ])
            .args(args)
            .output()?)
    }

    pub fn gpg(&self, args: &[&str]) -> Checked<Output> {
        success(self.command("gpg").args(args).output()?)
    }

    pub fn key(&self) -> Checked<String> {
        self.gpg(&[
            "--batch",
            "--pinentry-mode",
            "loopback",
            "--passphrase",
            "",
            "--quick-generate-key",
            "GP GYX <gpgyx@localhost>",
            "default",
            "default",
            "never",
        ])?;
        let output =
            self.gpg(&["--batch", "--with-colons", "--list-keys"])?;
        let listing = String::from_utf8(output.stdout)?;
        listing
            .lines()
            .find(|line| line.starts_with("fpr:"))
            .and_then(|line| line.split(':').nth(9))
            .map(str::to_owned)
            .ok_or_else(|| "generated fingerprint missing".into())
    }

    pub fn default_key(&self) -> Checked<String> {
        let key = self.key()?;
        success(self.gpgyx(&[
            "config",
            "default-key",
            &key,
            "--yes",
        ])?)?;
        Ok(key)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        // the agent dies with the temporary home anyway, this only
        // speeds it up
        let _stopped = self
            .command("gpgconf")
            .args(["--kill", "all"])
            .stderr(Stdio::null())
            .status();
    }
}
