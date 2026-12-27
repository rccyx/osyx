use super::{
    Error,
    error::{ReadSnafu, TerminalSnafu, WriteSnafu},
};
use crate::agent::Prompt;
use snafu::{ResultExt, ensure};
use std::io::{self, BufRead, IsTerminal, Write};

// A prompt without a reply channel only shows a code to type on the
// device
pub(super) fn answer(mut prompt: Prompt) -> Result<(), Error> {
    let message = format!(
        "{}: {}",
        tui::escape_control(&prompt.name),
        prompt.question.message()
    );
    let Some(reply) = prompt.reply.take() else {
        writeln!(io::stderr().lock(), "{message}")
            .context(WriteSnafu)?;
        return Ok(());
    };
    let answer = if !prompt.question.confirmation() {
        _read(&message)?
    } else if confirm(&message)? {
        "yes".into()
    } else {
        "no".into()
    };
    let _answered = reply.send(answer);
    Ok(())
}

pub(super) fn confirm(question: &str) -> Result<bool, Error> {
    Ok(matches!(
        _read(&format!("{question} [y/N]"))?
            .to_ascii_lowercase()
            .as_str(),
        "y" | "yes"
    ))
}

fn _read(message: &str) -> Result<String, Error> {
    let stdin = io::stdin();
    ensure!(stdin.is_terminal(), TerminalSnafu);
    let mut stderr = io::stderr().lock();
    write!(stderr, "{message}: ").context(WriteSnafu)?;
    stderr.flush().context(WriteSnafu)?;
    let mut value = String::new();
    stdin.lock().read_line(&mut value).context(ReadSnafu)?;
    Ok(value.trim_end_matches(['\r', '\n']).to_owned())
}
