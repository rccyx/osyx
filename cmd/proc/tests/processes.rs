use proc::{Action, Identity, Monitor, signal};
use std::{
    error::Error,
    os::unix::process::ExitStatusExt,
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

type Outcome<T = ()> = Result<T, Box<dyn Error>>;

struct ChildGuard(Child);

impl Drop for ChildGuard {
    fn drop(&mut self) {
        let _killed = self.0.kill();
        let _reaped = self.0.wait();
    }
}

fn child() -> Outcome<ChildGuard> {
    Ok(ChildGuard(
        Command::new("/bin/sleep")
            .arg("60")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?,
    ))
}

fn identify(
    child: &ChildGuard,
    monitor: &mut Monitor,
) -> Outcome<Identity> {
    let snapshot = monitor.sample()?;
    Ok(snapshot
        .processes
        .iter()
        .find(|process| process.id.pid == child.0.id())
        .ok_or("child missing from /proc")?
        .id)
}

fn wait_state(id: Identity, stopped: bool) -> Outcome {
    let mut monitor = Monitor::new();
    let deadline = Instant::now()
        .checked_add(Duration::from_secs(3))
        .ok_or("clock overflow")?;
    loop {
        let snapshot = monitor.sample()?;
        let process = snapshot.find(id).ok_or("child disappeared")?;
        if (process.state == 'T') == stopped {
            return Ok(());
        }
        assert!(
            Instant::now() < deadline,
            "child didn't change state"
        );
        std::thread::yield_now();
    }
}

#[test]
fn inspects_a_real_child_and_suspends_resumes_terminates_it()
-> Outcome {
    let mut child = child()?;
    let mut monitor = Monitor::new();
    let id = identify(&child, &mut monitor)?;
    let details = monitor.inspect(id)?;
    assert!(
        details
            .executable
            .as_deref()
            .is_some_and(|path| path.ends_with("/sleep"))
    );
    assert!(
        details
            .command
            .as_deref()
            .is_some_and(|command| command.contains("60"))
    );
    signal(id, Action::Pause)?;
    wait_state(id, true)?;
    signal(id, Action::Resume)?;
    wait_state(id, false)?;
    signal(id, Action::Terminate)?;
    assert_eq!(child.0.wait()?.signal(), Some(15));
    Ok(())
}

#[test]
fn refuses_stale_identities_and_force_kills_only_the_selected_child()
-> Outcome {
    let mut child = child()?;
    let id = identify(&child, &mut Monitor::new())?;
    let stale = Identity {
        start_ticks: id.start_ticks.saturating_add(1),
        ..id
    };
    assert!(signal(stale, Action::Kill).is_err());
    assert!(child.0.try_wait()?.is_none());
    signal(id, Action::Kill)?;
    assert_eq!(child.0.wait()?.signal(), Some(9));
    Ok(())
}

#[test]
fn refuses_to_signal_pid_one_or_itself() {
    for pid in [1, std::process::id()] {
        assert!(
            signal(
                Identity {
                    pid,
                    start_ticks: 0
                },
                Action::Kill
            )
            .is_err()
        );
    }
}
