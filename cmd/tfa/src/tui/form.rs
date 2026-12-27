use gpg_store::Name;
use zeroize::Zeroizing;

pub(super) struct Form {
    pub name: String,
    pub secret: Zeroizing<String>,
    pub editing: Option<Name>,
    pub focus_secret: bool,
}

// the input being typed into and the most bytes it may hold
struct Field<'a> {
    value: &'a mut String,
    limit: usize,
}

const SECRET_LIMIT: usize = 4096;

const NAME_LIMIT: usize = 128;

impl Form {
    pub fn new(editing: Option<Name>) -> Self {
        Self {
            name: editing
                .as_ref()
                .map_or_else(String::new, ToString::to_string),
            // reserved up front so typing never reallocates the secret
            secret: Zeroizing::new(String::with_capacity(
                SECRET_LIMIT,
            )),
            focus_secret: editing.is_some(),
            editing,
        }
    }

    pub fn append(&mut self, text: &str) {
        let field = if self.focus_secret {
            Field {
                value: &mut self.secret,
                limit: SECRET_LIMIT,
            }
        } else {
            Field {
                value: &mut self.name,
                limit: NAME_LIMIT,
            }
        };
        _fill(field, text);
    }

    pub fn backspace(&mut self) {
        if self.focus_secret {
            self.secret.pop();
        } else {
            self.name.pop();
        }
    }

    pub const fn next(&mut self) {
        if self.editing.is_none() {
            self.focus_secret = !self.focus_secret;
        }
    }
}

// a character that doesn't fit is skipped, a shorter one may still fit
fn _fill(field: Field<'_>, text: &str) {
    let Field { value, limit } = field;
    for ch in text.chars().filter(|ch| !ch.is_control()) {
        if value.len().saturating_add(ch.len_utf8()) <= limit {
            value.push(ch);
        }
    }
}
