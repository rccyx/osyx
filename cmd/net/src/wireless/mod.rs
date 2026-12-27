use crate::model::Request;
use std::sync::mpsc::Sender;
use tokio::sync::oneshot;

pub use error::Error;
pub use link::View;
pub use worker::{Launch, Notice, Worker};

mod bus;
mod error;
mod flow;
mod host;
mod iwd;
mod link;
mod nm;
mod worker;

struct Execution {
    request: Request,
    notices: Sender<Notice>,
    cancel: oneshot::Receiver<()>,
}
