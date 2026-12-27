use super::{
    Error,
    error::{NoTerminalSnafu, PromptSnafu, StdoutSnafu},
};
use snafu::{ResultExt, ensure};
use std::io::{self, IsTerminal, Write};

pub(super) fn answer(prompt: &str) -> Result<String, Error> {
    ensure!(io::stdin().is_terminal(), NoTerminalSnafu);
    let mut stdout = io::stdout();
    write!(stdout, "{prompt}").context(StdoutSnafu)?;
    stdout.flush().context(StdoutSnafu)?;
    let mut answer = String::new();
    io::stdin().read_line(&mut answer).context(PromptSnafu)?;
    Ok(answer.trim().into())
}
