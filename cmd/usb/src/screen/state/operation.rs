use super::{Action, Operation};

impl Operation {
    pub const fn label(&self) -> &'static str {
        match self {
            Self::Browse => "Opening files",
            Self::Mount(_) => "Mounting",
            Self::Unmount => "Unmounting",
            Self::Eject => "Ejecting",
            Self::Flash(_) => "Flashing",
            Self::Backup(_) => "Backing up",
            Self::Format { .. } => "Formatting",
            Self::Prepare { .. } => "Preparing drive",
        }
    }

    pub const fn cancelable(&self) -> bool {
        matches!(self, Self::Flash(_) | Self::Backup(_))
    }
}

impl Action {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Browse => "Browse files",
            Self::Mount => "Mount",
            Self::MountReadOnly => "Mount read-only",
            Self::Unmount => "Unmount",
            Self::Eject => "Safely eject",
            Self::Flash => "Flash image",
            Self::Backup => "Back up drive",
            Self::Format => "Format partition",
            Self::Prepare => "Prepare drive",
        }
    }
}
