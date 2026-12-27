use snafu::Snafu;
use std::io;
use tokio::time::error::Elapsed;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum Error {
    #[snafu(display("can't connect to the {scope} bus"))]
    Connect { scope: String, source: zbus::Error },

    #[snafu(display("systemd is unavailable in this scope"))]
    Unavailable { source: zbus::Error },

    #[snafu(display("can't open a systemd proxy"))]
    Proxy { source: zbus::Error },

    #[snafu(display("can't read {interface} properties"))]
    Properties {
        interface: String,
        source: zbus::Error,
    },

    #[snafu(display("can't list loaded units"))]
    Units { source: zbus::Error },

    #[snafu(display("can't list installed unit files"))]
    Files { source: zbus::Error },

    #[snafu(display("template unit file for {name} is unavailable"))]
    Template { name: String },

    #[snafu(display("can't read {path}"))]
    Read { path: String, source: io::Error },

    #[snafu(display("can't load {name}"))]
    Load { name: String, source: zbus::Error },

    #[snafu(display("can't read the processes of {name}"))]
    Processes { name: String, source: zbus::Error },

    #[snafu(display("can't reload systemd unit definitions"))]
    Reload { source: zbus::Error },

    #[snafu(display("can't {} {name}", verb))]
    Change {
        verb: &'static str,
        name: String,
        source: zbus::Error,
    },

    #[snafu(display("can't watch systemd jobs"))]
    Watch { source: zbus::Error },

    #[snafu(display("can't subscribe to systemd jobs"))]
    Subscribe { source: zbus::Error },

    #[snafu(display("{} {name}", label))]
    Job {
        label: &'static str,
        name: String,
        source: zbus::Error,
    },

    #[snafu(display("systemd didn't return a job for {name}"))]
    NoJob { name: String },

    #[snafu(display("can't decode a systemd job signal"))]
    Signal { source: zbus::Error },

    #[snafu(display(
        "systemd disconnected before the job completed"
    ))]
    Disconnected,

    #[snafu(display(
        "job still pending after 120 seconds, inspect systemd status"
    ))]
    Pending { source: Elapsed },

    #[snafu(display("systemd job for {name} ended with {outcome}"))]
    Failed { name: String, outcome: String },
}
