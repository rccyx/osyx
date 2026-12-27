use super::pane::Pane;
use crate::{
    error::{Result, RuleSnafu},
    store::{Direction, Entry, Transfer, Vlt},
};
use ratatui::widgets::ListState;
use snafu::{OptionExt, ensure};
use std::{env, path::PathBuf};

#[derive(Clone, Copy)]
pub(super) enum Action {
    NewFile,
    NewDirectory,
    Import,
    Export,
    Move,
    Rename,
    Delete,
    Search,
    Review,
    Cancel,
    Quit,
}

pub(super) const BROWSE_ACTIONS: &[Action] = &[
    Action::NewFile,
    Action::NewDirectory,
    Action::Import,
    Action::Export,
    Action::Move,
    Action::Rename,
    Action::Delete,
    Action::Search,
    Action::Quit,
];
const PICK_ACTIONS: &[Action] = &[Action::Review, Action::Cancel];

impl Action {
    pub(super) const fn label(self) -> &'static str {
        match self {
            Self::NewFile => "New text file",
            Self::NewDirectory => "New directory",
            Self::Import => "Import",
            Self::Export => "Export",
            Self::Move => "Move",
            Self::Rename => "Rename",
            Self::Delete => "Delete",
            Self::Search => "Search filenames",
            Self::Review => "Review transfer",
            Self::Cancel => "Cancel",
            Self::Quit => "Quit",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Focus {
    Main,
    Other,
    Actions,
}

pub(super) enum Input {
    NewFile,
    NewDirectory,
    Rename(Entry),
    Search,
}

impl Input {
    pub(super) const fn title(&self) -> &'static str {
        match self {
            Self::NewFile => "New text file",
            Self::NewDirectory => "New directory",
            Self::Rename(_) => "Rename",
            Self::Search => {
                "Search filenames in this directory and its subdirectories"
            }
        }
    }
}

pub(super) enum Review {
    Transfer(Transfer),
    Move {
        sources: Vec<Entry>,
        destination: PathBuf,
    },
    Delete(Vec<Entry>),
}

pub(super) struct Form {
    pub(super) kind: Input,
    pub(super) value: String,
}

pub(super) struct Confirmation {
    pub(super) operation: Review,
    pub(super) confirm: bool,
    pub(super) offset: u16,
}

pub(super) enum Popup {
    Input(Form),
    Review(Confirmation),
}

#[derive(Clone, Copy)]
pub(super) enum Pick {
    Import,
    Export,
    Move,
}

pub(super) struct Picker<'a> {
    pub(super) mode: Pick,
    pub(super) pane: Pane<'a>,
    sources: Vec<Entry>,
}

pub(super) struct State<'a> {
    pub(super) main: Pane<'a>,
    pub(super) picker: Option<Picker<'a>>,
    pub(super) focus: Focus,
    pub(super) actions: ListState,
    pub(super) popup: Option<Popup>,
    pub(super) message: String,
    pub(super) failed: bool,
}

impl<'a> State<'a> {
    pub(super) fn open(vlt: &'a Vlt) -> Result<Self> {
        Ok(Self {
            main: Pane::open(vlt, PathBuf::new())?,
            picker: None,
            focus: Focus::Main,
            actions: ListState::default().with_selected(Some(0)),
            popup: None,
            message: String::new(),
            failed: false,
        })
    }

    pub(super) const fn action_list(&self) -> &'static [Action] {
        if self.picker.is_some() {
            PICK_ACTIONS
        } else {
            BROWSE_ACTIONS
        }
    }

    pub(super) fn pane(&mut self) -> Option<&mut Pane<'a>> {
        match self.focus {
            Focus::Main => Some(&mut self.main),
            Focus::Other => {
                self.picker.as_mut().map(|picker| &mut picker.pane)
            }
            Focus::Actions => None,
        }
    }

    pub(super) const fn cycle(&mut self, forward: bool) {
        let two = self.picker.is_some();
        self.focus = match (self.focus, forward) {
            (Focus::Main, true) | (Focus::Actions, false) if two => {
                Focus::Other
            }
            (Focus::Main, _) | (Focus::Other, true) => Focus::Actions,
            (Focus::Actions, _) | (Focus::Other, false) => {
                Focus::Main
            }
        };
    }

    pub(super) const fn can_mark(&self) -> bool {
        matches!(
            (&self.picker, self.focus),
            (None, Focus::Main)
                | (
                    Some(Picker {
                        mode: Pick::Import,
                        ..
                    }),
                    Focus::Other
                )
        )
    }

    pub(super) fn pick(&mut self, mode: Pick) -> Result<()> {
        let local = !matches!(mode, Pick::Move);
        let sources = if matches!(mode, Pick::Import) {
            Vec::new()
        } else {
            self._source_selection()?
        };
        let path = if local {
            env::var_os("HOME").map(PathBuf::from).filter(|path| path.is_absolute())
                .context(RuleSnafu { message: "set HOME to an absolute path to browse local files" })?
        } else {
            self.main.path.clone()
        };
        let pane = Pane::open(self.main.vlt, path)?;
        self.picker = Some(Picker {
            mode,
            pane,
            sources,
        });
        self.focus = Focus::Other;
        self.actions.select(Some(0));
        Ok(())
    }

    fn _source_selection(&self) -> Result<Vec<Entry>> {
        let sources = self.main.picks()?;
        ensure!(
            !sources.is_empty(),
            RuleSnafu {
                message: "select something to transfer"
            }
        );
        Ok(sources)
    }

    pub(super) fn close_picker(&mut self) {
        self.picker = None;
        self.focus = Focus::Main;
        self.actions.select(Some(0));
    }

    pub(super) fn review_transfer(&self) -> Result<Review> {
        let picker = self.picker.as_ref().context(RuleSnafu {
            message: "choose a transfer first",
        })?;
        let (sources, destination) = match picker.mode {
            Pick::Import => {
                (picker.pane.marked()?, self.main.path.clone())
            }
            Pick::Export | Pick::Move => {
                (picker.sources.clone(), picker.pane.path.clone())
            }
        };
        ensure!(
            !sources.is_empty(),
            RuleSnafu {
                message: "mark the files or folders to import with Space before reviewing"
            }
        );
        let direction = match picker.mode {
            Pick::Import => Direction::Import,
            Pick::Export => Direction::Export,
            Pick::Move => {
                return Ok(Review::Move {
                    sources,
                    destination,
                });
            }
        };
        Ok(Review::Transfer(Transfer {
            direction,
            sources,
            destination,
        }))
    }

    pub(super) fn status(&mut self, message: String) {
        self.message = message;
        self.failed = false;
    }

    pub(super) fn fail(&mut self, error: &dyn std::error::Error) {
        self.message = tui::error_chain(error);
        self.failed = true;
    }

    pub(super) fn ask(&mut self, operation: Review) {
        self.popup = Some(Popup::Review(Confirmation {
            operation,
            confirm: false,
            offset: 0,
        }));
    }
}
