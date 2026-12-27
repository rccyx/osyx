use std::{
    env, fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output},
};
use tempfile::TempDir;

pub type Outcome = Result<(), Box<dyn std::error::Error>>;

pub type Checked<T> = Result<T, Box<dyn std::error::Error>>;

pub const COLORS: &str = "[mako]\nbg = \"080b05\"\n";

// a hook sees every switch, so the tests count with one
const HOOK: &str = "echo \"$1\" >> \"$HOME/switches\"";

// the real ones would change the desktop of whoever runs the tests
const PROGRAMS: [&str; 2] = ["thyx", "wallpaper"];

pub struct Repo<'a> {
    pub name: &'a str,
    pub files: &'a [(&'a str, &'a str)],
}

pub struct Fixture {
    _temporary: TempDir,
}

pub fn failure(output: Output, message: &str) -> Outcome {
    let stderr = String::from_utf8(output.stderr)?;
    if output.status.success() || !stderr.contains(message) {
        return Err(
            format!("expected {message:?} in: {stderr}").into()
        );
    }
    Ok(())
}

pub fn success(output: &Output) -> Outcome {
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into());
    }
    Ok(())
}

impl Fixture {
    pub fn new() -> Checked<Self> {
        let fixture = Self {
            _temporary: tempfile::tempdir()?,
        };
        for folder in [fixture.shipped(), fixture.personal()] {
            fs::create_dir_all(folder)?;
        }
        script(&fixture.hook("count"), HOOK)?;
        for program in PROGRAMS {
            script(
                &fixture.program(program),
                &format!("echo \"{program} $*\" >> \"$HOME/calls\""),
            )?;
        }
        Ok(fixture)
    }

    pub fn path(&self) -> &Path {
        self._temporary.path()
    }

    pub fn shipped(&self) -> PathBuf {
        self.path().join(".local/share/osyx/theming/flavors")
    }

    pub fn personal(&self) -> PathBuf {
        self.path().join(".config/osyx/theming/flavors")
    }

    pub fn hook(&self, name: &str) -> PathBuf {
        self.path().join(".config/osyx/theming/hooks").join(name)
    }

    pub fn program(&self, name: &str) -> PathBuf {
        self.path().join("bin").join(name)
    }

    pub fn shipped_template(&self, path: &str) -> PathBuf {
        self.path()
            .join(".local/share/osyx/theming/templates")
            .join(path)
    }

    pub fn personal_template(&self, path: &str) -> PathBuf {
        self.path()
            .join(".config/osyx/theming/templates")
            .join(path)
    }

    pub fn publish(&self, source: &Repo<'_>) -> Checked<PathBuf> {
        let repo =
            self.path().join("github/someone").join(source.name);
        fs::create_dir_all(&repo)?;
        for (file, text) in source.files {
            fs::write(repo.join(file), text)?;
        }
        self.commit(&repo)?;
        Ok(repo)
    }

    pub fn commit(&self, repo: &Path) -> Outcome {
        for arguments in [
            ["init", "--quiet"].as_slice(),
            &["add", "--all"],
            &["commit", "--quiet", "--message", "flavor"],
        ] {
            success(
                &self
                    ._command("git")
                    .arg("-C")
                    .arg(repo)
                    .args(arguments)
                    .output()?,
            )?;
        }
        Ok(())
    }

    pub fn flavors(&self, arguments: &[&str]) -> Checked<Output> {
        Ok(self
            ._command(env!("CARGO_BIN_EXE_flavors"))
            .args(arguments)
            .output()?)
    }

    pub fn activate(&self, name: &str) -> Outcome {
        write(
            &self.path().join(".local/state/osyx/theming/active"),
            &format!("{name}\n"),
        )
    }

    pub fn read(&self, path: &str) -> Checked<String> {
        Ok(fs::read_to_string(self.path().join(path))?)
    }

    pub fn switches(&self) -> Vec<String> {
        self._lines("switches")
    }

    pub fn calls(&self) -> Vec<String> {
        self._lines("calls")
    }

    fn _lines(&self, path: &str) -> Vec<String> {
        self.read(path)
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    fn _command(&self, program: &str) -> Command {
        let github = self.path().join("github");
        let system = env::var("PATH").unwrap_or_default();
        let mut command = Command::new(program);
        command
            .env_clear()
            .env("HOME", self.path())
            .env(
                "PATH",
                format!(
                    "{}:{system}",
                    self.path().join("bin").display()
                ),
            )
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_ALLOW_PROTOCOL", "file")
            .env("GIT_AUTHOR_NAME", "someone")
            .env("GIT_AUTHOR_EMAIL", "someone@example.com")
            .env("GIT_COMMITTER_NAME", "someone")
            .env("GIT_COMMITTER_EMAIL", "someone@example.com")
            .env("GIT_CONFIG_COUNT", "1")
            .env(
                "GIT_CONFIG_KEY_0",
                format!("url.file://{}/.insteadOf", github.display()),
            )
            .env("GIT_CONFIG_VALUE_0", "https://github.com/");
        command
    }
}

pub fn flavor(folder: &Path) -> Outcome {
    write(&folder.join("desktop.toml"), COLORS)
}

pub fn write(path: &Path, text: &str) -> Outcome {
    fs::create_dir_all(path.parent().unwrap_or(path))?;
    fs::write(path, text)?;
    Ok(())
}

pub fn script(path: &Path, body: &str) -> Outcome {
    write(path, &format!("#!/bin/sh\n{body}\n"))?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))?;
    Ok(())
}

pub fn warning(output: Output, message: &str) -> Outcome {
    success(&output)?;
    let stderr = String::from_utf8(output.stderr)?;
    if !stderr.contains(message) {
        return Err(
            format!("expected {message:?} in: {stderr}").into()
        );
    }
    Ok(())
}

pub fn names(folder: &Path) -> Checked<Vec<String>> {
    let mut names = fs::read_dir(folder)?
        .map(|entry| {
            Ok(entry?.file_name().to_string_lossy().into_owned())
        })
        .collect::<Checked<Vec<_>>>()?;
    names.sort_unstable();
    Ok(names)
}

pub fn btop(folder: &Path, text: &str) -> Outcome {
    write(&folder.join("colors"), text)?;
    write(
        &folder.join("template.toml"),
        "[files]\ncolors = \"~/.config/btop/colors\"\n",
    )
}
