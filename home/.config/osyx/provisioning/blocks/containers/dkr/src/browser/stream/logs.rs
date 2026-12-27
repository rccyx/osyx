use super::{Feed, Update};
use crate::engine::{Engine, Resource};
use bollard::{container::LogOutput, errors::Error as DockerError};
use futures_util::TryStreamExt;
use std::mem::take;
use tokio::{sync::mpsc, task::JoinSet};

pub(super) struct Followed {
    pub(super) targets: Vec<Resource>,
    pub(super) events: mpsc::Sender<Update>,
}

struct LogReader<'a> {
    feed: &'a Feed,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

#[derive(Clone, Copy)]
struct Part<'a> {
    stderr: bool,
    bytes: &'a [u8],
}

const LOG_BYTES: usize = 8192;

impl LogReader<'_> {
    fn _complete(&mut self, part: Part<'_>) -> Option<String> {
        let Part { stderr, bytes } = part;
        let buffer = if stderr {
            &mut self.stderr
        } else {
            &mut self.stdout
        };
        // overlong lines get cut at LOG_BYTES instead of growing forever
        let room = LOG_BYTES.saturating_sub(buffer.len());
        buffer.extend(bytes.iter().take(room));
        if !bytes.ends_with(b"\n") && buffer.len() < LOG_BYTES {
            return None;
        }
        let line = take(buffer);
        Some(self._line(&line))
    }

    fn _line(&self, bytes: &[u8]) -> String {
        let text = String::from_utf8_lossy(bytes);
        let text = text.trim_end_matches(['\r', '\n']);
        format!("{}  {text}", self.feed.target.name)
    }

    async fn _send(&self, line: String) -> bool {
        self.feed.events.send(Update::Append(line)).await.is_ok()
    }
}

pub(super) async fn follow_all(engine: Engine, followed: Followed) {
    let Followed { targets, events } = followed;
    let mut streams = JoinSet::new();
    for target in targets {
        let events = events.clone();
        streams
            .spawn(_follow(engine.clone(), Feed { target, events }));
    }
    while let Some(joined) = streams.join_next().await {
        let Err(error) = joined else {
            continue;
        };
        let line =
            format!("Log task failed: {}", tui::error_chain(&error));
        // a closed viewer has nobody left to tell
        let _sent = events.send(Update::Append(line)).await;
    }
}

async fn _follow(engine: Engine, feed: Feed) {
    let Err(error) = _read_logs(&engine, &feed).await else {
        return;
    };
    let Feed { target, events } = feed;
    let line =
        format!("{}  {}", target.name, tui::error_chain(&error));
    // a closed viewer has nobody left to tell
    let _sent = events.send(Update::Append(line)).await;
}

async fn _read_logs(
    engine: &Engine,
    feed: &Feed,
) -> Result<(), DockerError> {
    let mut stream = engine.logs(&feed.target.id);
    let mut reader = LogReader {
        feed,
        stdout: Vec::new(),
        stderr: Vec::new(),
    };
    while let Some(frame) = stream.try_next().await? {
        if !_read_frame(&mut reader, frame).await {
            return Ok(());
        }
    }
    _flush(reader).await;
    Ok(())
}

// false means the viewer closed, so reading on is pointless
async fn _read_frame(
    reader: &mut LogReader<'_>,
    frame: LogOutput,
) -> bool {
    let stderr = matches!(frame, LogOutput::StdErr { .. });
    for bytes in frame.as_ref().split_inclusive(|byte| *byte == b'\n')
    {
        let Some(line) = reader._complete(Part { stderr, bytes })
        else {
            continue;
        };
        if !reader._send(line).await {
            return false;
        }
    }
    true
}

async fn _flush(mut reader: LogReader<'_>) {
    for buffer in [take(&mut reader.stdout), take(&mut reader.stderr)]
    {
        if !buffer.is_empty()
            && !reader._send(reader._line(&buffer)).await
        {
            return;
        }
    }
}
