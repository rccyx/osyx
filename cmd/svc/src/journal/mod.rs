use crate::model::{Scope, unit_name};
use clap::Args;
use error::{
    CreateSnafu, DeniedSnafu, EncodeSnafu, ExitSnafu, NoOutputSnafu,
    ParseSnafu, ReadSnafu, RunSnafu, SpawnSnafu, WaitSnafu,
    WriteSnafu,
};
use serde_json::Value;
use snafu::{OptionExt, ResultExt, ensure};
use std::{
    fs::OpenOptions,
    io::Write,
    path::Path,
    process::{Command, Stdio},
};
use tokio::{
    io::{AsyncBufReadExt, BufReader},
    sync::mpsc,
};

pub use error::Error;

mod error;
#[cfg(test)]
#[path = "../../tests/unit/journal.rs"]
mod tests;

#[derive(Clone, Debug, Default, Args)]
pub struct Query {
    pub unit: Option<String>,
    #[arg(short, long)]
    pub follow: bool,
    #[arg(long, allow_hyphen_values = true)]
    pub boot: Option<String>,
    #[arg(long)]
    pub priority: Option<String>,
    #[arg(long)]
    pub since: Option<String>,
    #[arg(long)]
    pub kernel: bool,
    #[arg(short = 'n', long, default_value_t = 200)]
    pub lines: usize,
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub time: String,
    pub priority: String,
    pub source: String,
    pub message: String,
    pub raw: Value,
}

pub enum Event {
    Entry(Entry),
    End(Result<(), Error>),
}

pub struct Stream {
    pub scope: Scope,
    pub tx: mpsc::Sender<Event>,
}

impl Query {
    pub fn args(&self, scope: Scope) -> Vec<String> {
        let mut args = vec![
            "--no-pager".into(),
            match scope {
                Scope::System => "--system",
                Scope::User => "--user",
            }
            .into(),
            format!("--lines={}", self.lines),
        ];
        if let Some(unit) = &self.unit {
            args.push(format!("--unit={}", unit_name(unit)));
        }
        if let Some(boot) = &self.boot {
            args.push(format!("--boot={boot}"));
        }
        if let Some(priority) = &self.priority {
            args.push(format!("--priority={priority}"));
        }
        if let Some(since) = &self.since {
            args.push(format!("--since={since}"));
        }
        if self.kernel {
            args.push("--dmesg".into());
        }
        if self.follow {
            args.push("--follow".into());
        }
        args
    }
}

impl Entry {
    pub fn parse(line: &str) -> Result<Self, Error> {
        let raw: Value =
            serde_json::from_str(line).context(ParseSnafu)?;
        let time = _field(&raw, "__REALTIME_TIMESTAMP")
            .parse::<u64>()
            .ok()
            .map_or_else(
                || "-".into(),
                |us| {
                    let seconds = us / 1_000_000;
                    format!(
                        "{:02}:{:02}:{:02}Z",
                        seconds / 3600 % 24,
                        seconds / 60 % 60,
                        seconds % 60
                    )
                },
            );
        let priority = match _field(&raw, "PRIORITY").as_str() {
            "0" => "EMERG",
            "1" => "ALERT",
            "2" => "CRIT",
            "3" => "ERROR",
            "4" => "WARN",
            "5" => "NOTICE",
            "6" => "INFO",
            "7" => "DEBUG",
            _ => "?",
        }
        .into();
        let source = [
            "_SYSTEMD_USER_UNIT",
            "_SYSTEMD_UNIT",
            "SYSLOG_IDENTIFIER",
            "_COMM",
        ]
        .iter()
        .map(|key| _field(&raw, key))
        .find(|s| !s.is_empty())
        .unwrap_or_default();
        Ok(Self {
            time,
            priority,
            source,
            message: _field(&raw, "MESSAGE"),
            raw,
        })
    }

    pub fn line(&self) -> String {
        format!(
            "{}  {:<6}  {:<24} {}",
            self.time, self.priority, self.source, self.message
        )
    }
}

pub fn cli(query: &Query, scope: Scope) -> Result<(), Error> {
    let status = Command::new("journalctl")
        .args(query.args(scope))
        .status()
        .context(RunSnafu)?;
    ensure!(status.success(), ExitSnafu { status });
    Ok(())
}

pub async fn stream(query: Query, request: Stream) {
    let result = _stream(&query, &request).await;
    let _sent = request.tx.send(Event::End(result)).await;
}

pub fn export(entries: &[Entry], path: &Path) -> Result<(), Error> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .context(CreateSnafu { path })?;
    for entry in entries {
        serde_json::to_writer(&mut file, &entry.raw)
            .context(EncodeSnafu { path })?;
        writeln!(file).context(WriteSnafu { path })?;
    }
    Ok(())
}

async fn _stream(
    query: &Query,
    request: &Stream,
) -> Result<(), Error> {
    let mut child = tokio::process::Command::new("journalctl")
        .args(query.args(request.scope))
        .arg("--output=json")
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .context(SpawnSnafu)?;
    let stdout = child.stdout.take().context(NoOutputSnafu)?;
    let mut lines = BufReader::new(stdout).lines();
    while let Some(line) =
        lines.next_line().await.context(ReadSnafu)?
    {
        if request
            .tx
            .send(Event::Entry(Entry::parse(&line)?))
            .await
            .is_err()
        {
            return Ok(());
        }
    }
    let status = child.wait().await.context(WaitSnafu)?;
    ensure!(status.success(), DeniedSnafu { status });
    Ok(())
}

fn _field(value: &Value, key: &str) -> String {
    match value.get(key) {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Array(bytes)) => {
            let bytes: Option<Vec<u8>> = bytes
                .iter()
                .map(|v| u8::try_from(v.as_u64()?).ok())
                .collect();
            bytes.map_or_else(
                || "[multiple values]".into(),
                |b| String::from_utf8_lossy(&b).into_owned(),
            )
        }
        Some(value) if !value.is_null() => value.to_string(),
        _ => String::new(),
    }
}
