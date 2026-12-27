#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd,
)]
pub struct Identity {
    pub pid: u32,
    pub start_ticks: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Process {
    pub id: Identity,
    pub name: String,
    pub parent: u32,
    pub uid: Option<u32>,
    pub state: char,
    pub cpu: Option<u64>,
    pub rss: Option<u64>,
    pub threads: u32,
    pub age: u64,
    pub(crate) ticks: u64,
}

#[derive(Debug, Default)]
pub struct Snapshot {
    pub processes: Vec<Process>,
    /// Percentage of total logical CPU capacity, in hundredths of a percent.
    pub cpu: Option<u64>,
    pub memory_total: u64,
    pub memory_available: u64,
    pub inaccessible: usize,
}

#[derive(Debug)]
pub struct Details {
    pub executable: Option<String>,
    pub directory: Option<String>,
    pub command: Option<String>,
    pub user: Option<String>,
    pub swap: Option<u64>,
    pub pss: Option<u64>,
    pub read: Option<u64>,
    pub written: Option<u64>,
    pub read_rate: Option<u64>,
    pub write_rate: Option<u64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    Terminate,
    Kill,
    Pause,
    Resume,
}

impl Action {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Terminate => "Terminate",
            Self::Kill => "Force kill",
            Self::Pause => "Pause",
            Self::Resume => "Resume",
        }
    }
}

impl Process {
    #[must_use]
    pub const fn state_name(&self) -> &'static str {
        match self.state {
            'R' => "Running",
            'S' => "Sleeping",
            'D' => "Disk sleep",
            'T' | 't' => "Stopped",
            'Z' => "Zombie",
            'I' => "Idle",
            'X' | 'x' => "Dead",
            _ => "Unknown",
        }
    }
}

impl Snapshot {
    #[must_use]
    pub const fn memory_used(&self) -> u64 {
        self.memory_total.saturating_sub(self.memory_available)
    }

    #[must_use]
    pub fn find(&self, id: Identity) -> Option<&Process> {
        self.processes.iter().find(|process| process.id == id)
    }
}
