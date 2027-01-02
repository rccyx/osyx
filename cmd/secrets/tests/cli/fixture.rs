use std::{
    error::Error,
    fs::{self, Permissions},
    io::Write,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};
use tempfile::TempDir;

pub type Outcome<T = ()> = Result<T, Box<dyn Error>>;

// its own home, keys and repository, so a test never reaches the real ones
pub struct Machine {
    pub old: String,
    pub new: String,
    _directory: TempDir,
}

pub struct Text<'a> {
    pub name: &'a str,
    pub text: &'a str,
}

pub struct Input<'a> {
    pub args: &'a [&'a str],
    pub bytes: &'a [u8],
}

pub struct Shim<'a> {
    pub program: &'a str,
    pub when: &'a str,
    pub script: &'a str,
}

pub const BRANCH: &str = "trunk";

pub const EXPIRED: &str = "Expired";

const PATH: &str = "/usr/local/bin:/usr/bin:/bin";

const DATE: &str = "2026-02-03T04:05:06+0700";

impl Machine {
    pub fn new() -> Outcome<Self> {
        let mut machine = Self {
            old: String::new(),
            new: String::new(),
            _directory: tempfile::tempdir()?,
        };
        for folder in ["gnupg", "bin", "data/yx-secrets"] {
            let path = machine.path(folder);
            fs::create_dir_all(&path)?;
            fs::set_permissions(path, Permissions::from_mode(0o700))?;
        }
        machine.old = machine.key("Old")?;
        machine.new = machine.key("New")?;
        machine.git(&["init", "--quiet", "-b", BRANCH])?;
        Ok(machine)
    }

    // two versions of one file, one that never changes, and a merge
    pub fn with_history() -> Outcome<Self> {
        let machine = Self::new()?;
        machine.write(&Text {
            name: ".gpg-id",
            text: &format!("{}\n", machine.old),
        })?;
        machine.secret(&Text {
            name: "vault/mail.gpg",
            text: "first",
        })?;
        machine.secret(&Text {
            name: "otp/bank.gpg",
            text: "stays",
        })?;
        machine.commit("one\n\nwith a body")?;
        machine.git(&["checkout", "--quiet", "-b", "side"])?;
        machine.secret(&Text {
            name: "vault/wifi.gpg",
            text: "side",
        })?;
        machine.commit("side")?;
        machine.git(&["checkout", "--quiet", BRANCH])?;
        machine.secret(&Text {
            name: "vault/mail.gpg",
            text: "second",
        })?;
        machine.commit("two")?;
        machine.git(&["merge", "--quiet", "-m", "merge", "side"])?;
        machine.git(&["branch", "--quiet", "-D", "side"])?;
        Ok(machine)
    }

    pub fn with_remote() -> Outcome<Self> {
        let machine = Self::with_history()?;
        let remote = machine.path("remote.git");
        let remote = remote.display().to_string();
        machine.git(&["init", "--quiet", "--bare", &remote])?;
        machine.git(&["remote", "add", "origin", &remote])?;
        machine.git(&["push", "--quiet", "-u", "origin", BRANCH])?;
        Ok(machine)
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self._directory.path().join(name)
    }

    pub fn file(&self, name: &str) -> PathBuf {
        self.path("data/yx-secrets").join(name)
    }

    pub fn old_branch(&self) -> String {
        let start = self.old.len().saturating_sub(16);
        format!("old-{}", self.old.get(start..).unwrap_or_default())
    }

    pub fn write(&self, file: &Text<'_>) -> Outcome {
        let Text { name, text } = *file;
        let path = self.file(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        Ok(fs::write(path, text)?)
    }

    pub fn secret(&self, file: &Text<'_>) -> Outcome {
        let Text { name, text } = *file;
        self.write(&Text { name, text: "" })?;
        let sealed = self.gpg(&Input {
            args: &["--trust-model", "always", "-e", "-r", &self.old],
            bytes: text.as_bytes(),
        })?;
        Ok(fs::write(self.file(name), sealed)?)
    }

    pub fn commit(&self, message: &str) -> Outcome {
        self.git(&["add", "--all"])?;
        self.git(&["commit", "--quiet", "-m", message])?;
        Ok(())
    }

    // what a file said in a commit, and the key it needs
    pub fn opened(&self, version: &str) -> Outcome<(String, String)> {
        let sealed = _passed(
            self.command("git").args(["cat-file", "blob", version]),
            &[],
        )?
        .stdout;
        let text = String::from_utf8(self.gpg(&Input {
            args: &["-d"],
            bytes: &sealed,
        })?)?;
        let status = self.gpg(&Input {
            args: &["--status-fd", "1", "-o", "/dev/null", "-d"],
            bytes: &sealed,
        })?;
        let status = String::from_utf8(status)?;
        let key = status
            .lines()
            .find_map(|line| {
                line.strip_prefix("[GNUPG:] DECRYPTION_KEY ")
            })
            .and_then(|line| line.split(' ').nth(1))
            .ok_or("gpg named no key")?;
        Ok((text, key.to_owned()))
    }

    // the expired one is made in the past
    pub fn key(&self, name: &str) -> Outcome<String> {
        let expired = name == EXPIRED;
        let mut args = Vec::new();
        if expired {
            args.extend(["--faked-system-time", "20200101T000000"]);
        }
        args.extend([
            "--status-fd",
            "1",
            "--pinentry-mode",
            "loopback",
            "--passphrase",
            "",
            "--quick-generate-key",
            name,
            "rsa2048",
            "encr",
            if expired { "1d" } else { "0" },
        ]);
        let status = String::from_utf8(self.gpg(&Input {
            args: &args,
            bytes: &[],
        })?)?;
        Ok(status
            .lines()
            .find(|line| line.contains("KEY_CREATED"))
            .and_then(|line| line.split(' ').nth(3))
            .ok_or("gpg made no key")?
            .to_owned())
    }

    pub fn gpg(&self, input: &Input<'_>) -> Outcome<Vec<u8>> {
        let mut command = self.command("gpg");
        command.args(["--batch", "--quiet"]).args(input.args);
        Ok(_passed(&mut command, input.bytes)?.stdout)
    }

    pub fn git(&self, args: &[&str]) -> Outcome<String> {
        let output = _passed(self.command("git").args(args), &[])?;
        Ok(String::from_utf8(output.stdout)?.trim().to_owned())
    }

    pub fn migrate(&self, args: &[&str]) -> Outcome<Output> {
        self.answer(&Input { args, bytes: &[] })
    }

    pub fn answer(&self, input: &Input<'_>) -> Outcome<Output> {
        let mut command = self.command(env!("CARGO_BIN_EXE_secrets"));
        command.arg("migrate").args(input.args);
        _run(&mut command, input.bytes)
    }

    // runs a script when the command calls this program in this way
    pub fn shim(&self, shim: &Shim<'_>) -> Outcome {
        let Shim {
            program,
            when,
            script,
        } = shim;
        let path = self.path("bin").join(program);
        fs::write(
            &path,
            format!(
                "#!/bin/sh\nreal=/usr/bin/{program}\n\
                 case \"$*\" in\n{when})\n{script}\n;;\nesac\n\
                 exec $real \"$@\"\n"
            ),
        )?;
        Ok(fs::set_permissions(path, Permissions::from_mode(0o700))?)
    }

    pub fn unshim(&self, program: &str) -> Outcome {
        Ok(fs::remove_file(self.path("bin").join(program))?)
    }

    pub fn command(&self, program: &str) -> Command {
        let home = self._directory.path();
        let bin = home.join("bin").display().to_string();
        let mut command = Command::new(program);
        command
            .env_clear()
            .env("PATH", format!("{bin}:{PATH}"))
            .env("HOME", home)
            .env("TMPDIR", home)
            .env("XDG_DATA_HOME", home.join("data"))
            .env("XDG_CONFIG_HOME", home.join("config"))
            .env("GNUPGHOME", home.join("gnupg"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "Ada Author")
            .env("GIT_AUTHOR_EMAIL", "ada@example.com")
            .env("GIT_AUTHOR_DATE", DATE)
            .env("GIT_COMMITTER_NAME", "Cy Committer")
            .env("GIT_COMMITTER_EMAIL", "cy@example.com")
            .env("GIT_COMMITTER_DATE", DATE)
            .current_dir(home.join("data/yx-secrets"));
        command
    }
}

impl Drop for Machine {
    fn drop(&mut self) {
        for args in [&["--kill", "all"][..], &["--remove-socketdir"]]
        {
            // a test that already ended has nobody left to tell
            let _stopped =
                self.command("gpgconf").args(args).output();
        }
    }
}

pub fn text(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

pub fn exists(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}

fn _passed(command: &mut Command, input: &[u8]) -> Outcome<Output> {
    let output = _run(command, input)?;
    if output.status.success() {
        return Ok(output);
    }
    Err(format!("{command:?}: {}", text(&output)).into())
}

fn _run(command: &mut Command, input: &[u8]) -> Outcome<Output> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    // a command that fails early doesn't read its input
    let _written =
        child.stdin.take().map(|mut stdin| stdin.write_all(input));
    Ok(child.wait_with_output()?)
}
