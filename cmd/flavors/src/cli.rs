use clap::{Parser, Subcommand};

/// Pick, switch, add and remove flavors
#[derive(Parser)]
#[command(name = "flavors")]
pub struct Args {
    #[command(subcommand)]
    pub action: Option<Action>,
}

#[derive(Subcommand)]
pub enum Action {
    /// Switch to a flavor
    Switch {
        /// Leave it out to fill in the current flavor again
        name: Option<String>,
    },
    /// Move to the next flavor
    Rotate,
    /// Download a flavor from git and switch to it
    Add {
        /// user/repo on GitHub, gitlab.com/user/repo, or any git address
        source: String,
    },
    /// Delete one of the flavors in ~/.config/osyx
    #[command(visible_alias = "rm")]
    Remove { name: String },
}
