use super::error::{AddressSnafu, Error, NameSnafu};
use snafu::{OptionExt, ensure};

pub struct Source {
    pub address: String,
    pub name: String,
}

impl Source {
    pub fn parse(text: &str) -> Result<Self, Error> {
        let text = text.trim_end_matches('/');
        let address =
            _address(text).context(AddressSnafu { text })?;
        let name = text
            .rsplit(['/', ':'])
            .next()
            .unwrap_or(text)
            .trim_end_matches(".git")
            .to_lowercase();
        ensure!(_is_name(&name), NameSnafu { name });
        Ok(Self { address, name })
    }
}

fn _address(text: &str) -> Option<String> {
    let local = ["/", "./", "../"]
        .iter()
        .any(|start| text.starts_with(start));
    if local || text.contains(':') {
        return Some(text.to_owned());
    }
    let (host, path) = text.split_once('/')?;
    if host.contains('.') {
        return Some(format!("https://{text}"));
    }
    (!host.is_empty() && !path.contains('/'))
        .then(|| format!("https://github.com/{text}"))
}

fn _is_name(name: &str) -> bool {
    name.starts_with(|first: char| first.is_ascii_alphanumeric())
        && name.chars().all(|letter| {
            letter.is_ascii_alphanumeric()
                || matches!(letter, '-' | '_')
        })
}
