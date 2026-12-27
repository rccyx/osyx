use error::{Error, HomeSnafu, LoopSnafu, ReadSnafu, ServiceSnafu};
use snafu::{OptionExt, ResultExt, ensure};
use std::{env, fs, iter, path::PathBuf};

mod error;

#[cfg(test)]
#[path = "../../tests/unit/auth.rs"]
mod tests;

enum Pam<'a> {
    Fingerprint,
    Include(&'a str),
    Other,
}

const SERVICES: [&str; 3] = ["sudo", "hyprlock", "common-auth"];

const SETTING: &str = "auth:fingerprint:enabled";

pub fn report() -> Vec<String> {
    let mut lines =
        SERVICES.into_iter().map(_pam_line).collect::<Vec<_>>();
    lines.push(_native_line());
    lines
}

fn _pam_line(service: &str) -> String {
    match _inspect(service, &mut Vec::new()) {
        Ok(Some(path)) => {
            format!("{service} · fingerprint PAM entry via {path}")
        }
        Ok(None) => format!(
            "{service} · no fingerprint entry in the auth stack"
        ),
        Err(error) => format!(
            "{service} · unavailable ({})",
            tui::error_chain(&error)
        ),
    }
}

fn _inspect(
    service: &str,
    stack: &mut Vec<String>,
) -> Result<Option<String>, Error> {
    ensure!(
        !stack.iter().any(|name| name == service),
        LoopSnafu { service }
    );
    ensure!(_valid(service), ServiceSnafu { service });
    stack.push(service.to_owned());
    let found = _inspect_file(service, stack);
    stack.pop();
    found
}

fn _valid(service: &str) -> bool {
    !service.is_empty()
        && service.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || b"_.-".contains(&byte)
        })
        && !matches!(service, "." | "..")
}

fn _inspect_file(
    service: &str,
    stack: &mut Vec<String>,
) -> Result<Option<String>, Error> {
    let path = PathBuf::from("/etc/pam.d").join(service);
    let config = fs::read_to_string(&path)
        .context(ReadSnafu { path: &path })?;
    for line in config.lines().map(_strip) {
        let found = match _entry(line) {
            Pam::Fingerprint => Some(stack.join(" → ")),
            Pam::Include(name) => _inspect(name, stack)?,
            Pam::Other => None,
        };
        if found.is_some() {
            return Ok(found);
        }
    }
    Ok(None)
}

fn _entry(line: &str) -> Pam<'_> {
    let mut words = line.split_whitespace();
    match words.next() {
        Some("@include") => {
            return words.next().map_or(Pam::Other, Pam::Include);
        }
        Some("auth" | "-auth") => {}
        _ => return Pam::Other,
    }
    let Some(control) = words.next() else {
        return Pam::Other;
    };
    if matches!(control, "include" | "substack") {
        return words.next().map_or(Pam::Other, Pam::Include);
    }
    if control.starts_with('[') && !control.ends_with(']') {
        let _skipped =
            words.by_ref().find(|word| word.ends_with(']'));
    }
    if words.next().is_some_and(|word| {
        word.rsplit('/').next() == Some("pam_fprintd.so")
    }) {
        Pam::Fingerprint
    } else {
        Pam::Other
    }
}

fn _native_line() -> String {
    match _native() {
        Ok(setting) => format!("Hyprlock native · {setting}"),
        Err(error) => format!(
            "Hyprlock native · unavailable ({})",
            tui::error_chain(&error)
        ),
    }
}

fn _native() -> Result<String, Error> {
    let path = _config()?.join("hypr/hyprlock.conf");
    let text = fs::read_to_string(&path)
        .context(ReadSnafu { path: &path })?;
    Ok(format!("{} in {}", _native_setting(&text), path.display()))
}

fn _config() -> Result<PathBuf, Error> {
    if let Some(config) =
        env::var_os("XDG_CONFIG_HOME").map(PathBuf::from)
        && config.is_absolute()
    {
        return Ok(config);
    }
    env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|home| home.is_absolute())
        .map(|home| home.join(".config"))
        .context(HomeSnafu)
}

fn _native_setting(text: &str) -> &'static str {
    let mut scopes = Vec::new();
    let mut setting = "no explicit fingerprint setting";
    for line in text.lines().map(_strip) {
        if let Some(scope) = line.strip_suffix('{') {
            scopes.push(scope.trim());
            continue;
        }
        if line == "}" {
            scopes.pop();
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let path = scopes
            .iter()
            .copied()
            .chain(iter::once(key.trim()))
            .collect::<Vec<_>>()
            .join(":");
        if path == SETTING {
            setting = _toggle(value.trim());
        }
    }
    setting
}

fn _toggle(value: &str) -> &'static str {
    match value {
        "true" | "yes" | "on" | "1" => "enabled explicitly",
        "false" | "no" | "off" | "0" => "disabled explicitly",
        _ => "unrecognized fingerprint value",
    }
}

fn _strip(line: &str) -> &str {
    line.split('#').next().unwrap_or_default().trim()
}
