use super::Browser;
use crate::{
    error::{ImportCancelledSnafu, Result, RuleSnafu},
    store::{Import, ImportControl, Transfer, Vlt},
};
use snafu::OptionExt;
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, sync_channel},
    },
    thread::{self, JoinHandle},
};

pub(super) struct Job {
    control: Arc<ImportControl>,
    progress: Receiver<PathBuf>,
    worker: Option<JoinHandle<Result<()>>>,
}

impl Browser<'_> {
    pub(super) fn _start_import(
        &mut self,
        transfer: Transfer,
    ) -> Result<()> {
        self.import =
            Some(Job::start(self.vlt.duplicate()?, transfer));
        self.state.status("Starting import. Esc cancels.".into());
        Ok(())
    }

    pub(super) fn _poll_import(&mut self) {
        let Some(job) = &mut self.import else { return };
        if let Some(path) = job.progress.try_iter().last()
            && !job.control.cancel.load(Ordering::Relaxed)
        {
            self.state.status(format!(
                "Encrypting {} · Esc cancels",
                path.display()
            ));
        }
        let Some(result) = job.finish() else { return };
        self.import = None;
        if let Err(error) = self._import_done(result) {
            self.state.fail(&error);
        }
    }

    fn _import_done(&mut self, result: Result<()>) -> Result<()> {
        self.state.main.reload()?;
        result?;
        self.state.close_picker();
        self.state.main.marks.clear();
        self.state.status("Import complete".into());
        Ok(())
    }
}

impl Job {
    fn start(vlt: Vlt, transfer: Transfer) -> Self {
        let (sender, progress) = sync_channel(1);
        let control = Arc::new(ImportControl {
            cancel: AtomicBool::new(false),
            progress: sender,
        });
        let worker = thread::spawn({
            let control = Arc::clone(&control);
            move || Self::_run(&vlt, &Work { transfer, control })
        });
        Self {
            control,
            progress,
            worker: Some(worker),
        }
    }

    fn _run(vlt: &Vlt, work: &Work) -> Result<()> {
        let result = vlt.import(Import {
            transfer: &work.transfer,
            control: &work.control,
        });
        if result.is_err()
            && work.control.cancel.load(Ordering::Relaxed)
        {
            return ImportCancelledSnafu.fail();
        }
        result
    }

    pub(super) fn cancel(&self) {
        self.control.cancel.store(true, Ordering::Relaxed);
    }

    fn finish(&mut self) -> Option<Result<()>> {
        if !self.worker.as_ref().is_some_and(JoinHandle::is_finished)
        {
            return None;
        }
        Some(self._join())
    }

    fn _join(&mut self) -> Result<()> {
        let worker = self.worker.take().context(RuleSnafu {
            message: "import worker is missing",
        })?;
        worker.join().ok().context(RuleSnafu {
            message: "import worker stopped unexpectedly",
        })?
    }
}

struct Work {
    transfer: Transfer,
    control: Arc<ImportControl>,
}

impl Drop for Job {
    fn drop(&mut self) {
        if let Some(worker) = self.worker.take() {
            self.cancel();
            let _finished = worker.join();
        }
    }
}
