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
            Self::Prepare { .. } => "Erasing drive",
        }
    }

    pub const fn cancelable(&self) -> bool {
        matches!(self, Self::Flash(_) | Self::Backup(_))
    }

    pub const fn needs_unmount(&self) -> bool {
        matches!(
            self,
            Self::Flash(_)
                | Self::Backup(_)
                | Self::Format { .. }
                | Self::Prepare { .. }
        )
    }

    // these two read or write the drive itself, not its files
    pub const fn needs_password(&self) -> bool {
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
            Self::Flash => "Flash an image",
            Self::Backup => "Back up the drive",
            Self::Format => "Erase partition",
            Self::Prepare => "Erase drive",
        }
    }

    pub const fn hint(self) -> &'static str {
        match self {
            Self::Browse => "Look through the files and copy them",
            Self::Mount => "Open it so your other apps can use it",
            Self::MountReadOnly => "Open it, but nothing can change",
            Self::Unmount => "Close it for your other apps",
            Self::Eject => "Make it safe to unplug",
            Self::Flash => "Put an ISO on the whole drive to boot it",
            Self::Backup => "Save the whole drive into one file",
            Self::Format => "Delete this partition's files",
            Self::Prepare => "Delete everything and start empty",
        }
    }
}
