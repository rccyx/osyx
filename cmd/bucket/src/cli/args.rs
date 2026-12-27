use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    about = "Browse and transfer files in S3 and R2, no command opens the TUI"
)]
pub(super) struct Args {
    #[arg(long, global = true, env = "AWS_PROFILE")]
    pub profile: Option<String>,
    #[arg(long, global = true, env = "AWS_REGION")]
    pub region: Option<String>,
    #[arg(long, global = true, env = "AWS_ENDPOINT_URL_S3")]
    pub endpoint: Option<String>,
    #[arg(long, global = true)]
    pub bucket: Option<String>,
    #[command(subcommand)]
    pub command: Option<Action>,
}

#[derive(Subcommand)]
pub(super) enum Action {
    #[command(
        about = "Upload local files or directories into a remote prefix."
    )]
    Upload {
        #[arg(required = true)]
        sources: Vec<PathBuf>,
        #[arg(long = "to")]
        destination: String,
    },
    #[command(about = "Download objects or prefixes ending in /.")]
    Download {
        #[arg(required = true)]
        sources: Vec<String>,
        #[arg(long = "to", default_value = ".")]
        destination: PathBuf,
    },
    #[command(
        about = "List buckets, or objects immediately under a prefix."
    )]
    Ls { location: Option<String> },
    #[command(
        about = "Show object metadata, or bucket public-access settings."
    )]
    Info { location: String },
    #[command(about = "Create a remote folder marker.")]
    Mkdir { location: String },
    #[command(
        about = "Delete objects or whole prefixes after typed confirmation."
    )]
    Rm {
        #[arg(required = true)]
        locations: Vec<String>,
    },
    #[command(about = "Create a private bucket.")]
    Create { name: String },
    #[command(
        about = "Delete a bucket and all its contents after typed confirmation."
    )]
    Delete { name: String },
}
