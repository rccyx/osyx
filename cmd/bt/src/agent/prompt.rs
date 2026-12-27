use tokio::sync::oneshot;

#[derive(Debug)]
pub enum Question {
    Confirm(u32),
    Authorize,
    Service(String),
    Pin,
    Passkey,
    Display(String),
}

#[derive(Debug)]
pub struct Prompt {
    pub name: String,
    pub question: Question,
    pub reply: Option<oneshot::Sender<String>>,
}

impl Question {
    pub fn message(&self) -> String {
        match self {
            Self::Confirm(code) => {
                format!("Does the device display {code:06}?")
            }
            Self::Authorize => "Allow pairing?".into(),
            Self::Service(uuid) => {
                format!(
                    "Authorize service {}?",
                    tui::escape_control(uuid)
                )
            }
            Self::Pin => "Enter PIN".into(),
            Self::Passkey => {
                "Enter passkey (up to six digits)".into()
            }
            Self::Display(code) => format!(
                "Enter {} on the device",
                tui::escape_control(code)
            ),
        }
    }

    pub const fn confirmation(&self) -> bool {
        matches!(
            self,
            Self::Confirm(_) | Self::Authorize | Self::Service(_)
        )
    }
}
