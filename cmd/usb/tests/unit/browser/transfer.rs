use super::{
    Control, Request, Review, execute, review, usb_directory,
};
use std::{
    error::Error,
    fs::{self, File, Permissions},
    os::unix::fs::{PermissionsExt, symlink},
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

type Outcome = Result<(), Box<dyn Error>>;

#[test]
fn usb_directory_cannot_escape_or_follow_symlink() -> Outcome {
    let root = tempfile::tempdir()?;
    let dir = File::open(root.path())?;
    symlink("/", root.path().join("escape"))?;
    assert!(usb_directory(&dir, Path::new("..")).is_err());
    assert!(usb_directory(&dir, Path::new("escape")).is_err());
    Ok(())
}

#[test]
fn refuses_destination_inside_selected_directory() -> Outcome {
    let root = tempfile::tempdir()?;
    fs::create_dir_all(root.path().join("tree/child"))?;
    let source = File::open(root.path())?;
    let target = File::open(root.path().join("tree/child"))?;
    let nested = review(Review {
        source: &source,
        target: &target,
        names: vec!["tree".into()],
    });
    assert!(nested.is_err());
    let parent = review(Review {
        source: &source,
        target: &target,
        names: vec!["..".into()],
    });
    assert!(parent.is_err());
    Ok(())
}

#[test]
fn file_appearing_after_review_is_not_overwritten() -> Outcome {
    let a = tempfile::tempdir()?;
    let b = tempfile::tempdir()?;
    fs::write(a.path().join("a.txt"), b"source")?;
    let source = File::open(a.path())?;
    let target = File::open(b.path())?;
    let picks = review(Review {
        source: &source,
        target: &target,
        names: vec!["a.txt".into()],
    })?;
    fs::write(b.path().join("a.txt"), b"appeared after review")?;
    let cancel = AtomicBool::new(false);
    let mut report = |_| {};
    let moved = execute(
        &Request {
            source,
            target,
            picks,
            moving: true,
        },
        Control {
            cancel: &cancel,
            report: &mut report,
        },
    );
    assert!(moved.is_err());
    assert_eq!(
        fs::read(b.path().join("a.txt"))?,
        b"appeared after review"
    );
    assert_eq!(fs::read(a.path().join("a.txt"))?, b"source");
    assert_eq!(fs::read_dir(b.path())?.count(), 1);
    Ok(())
}

#[test]
fn a_canceled_copy_leaves_nothing_and_can_run_again() -> Outcome {
    let a = tempfile::tempdir()?;
    let b = tempfile::tempdir()?;
    let script = a.path().join("run.sh");
    fs::write(&script, "#!/bin/sh")?;
    fs::set_permissions(&script, Permissions::from_mode(0o755))?;
    let source = File::open(a.path())?;
    let target = File::open(b.path())?;
    let request = Request {
        picks: review(Review {
            source: &source,
            target: &target,
            names: vec!["run.sh".into()],
        })?,
        source,
        target,
        moving: false,
    };
    let cancel = AtomicBool::new(false);
    let mut stop = |_| cancel.store(true, Ordering::Relaxed);
    let canceled = execute(
        &request,
        Control {
            cancel: &cancel,
            report: &mut stop,
        },
    );
    assert!(canceled.is_err());
    assert_eq!(fs::read_dir(b.path())?.count(), 0);
    cancel.store(false, Ordering::Relaxed);
    let mut report = |_| {};
    execute(
        &request,
        Control {
            cancel: &cancel,
            report: &mut report,
        },
    )?;
    let copied = fs::metadata(b.path().join("run.sh"))?;
    assert_ne!(copied.permissions().mode() & 0o100, 0);
    Ok(())
}

#[test]
fn reviewed_move_publishes_file_and_removes_original() -> Outcome {
    let a = tempfile::tempdir()?;
    let b = tempfile::tempdir()?;
    fs::write(a.path().join("a.txt"), "test content")?;
    let source = File::open(a.path())?;
    let target = File::open(b.path())?;
    let picks = review(Review {
        source: &source,
        target: &target,
        names: vec!["a.txt".into()],
    })?;
    let cancel = AtomicBool::new(false);
    let mut report = |_| {};
    execute(
        &Request {
            source,
            target,
            picks,
            moving: true,
        },
        Control {
            cancel: &cancel,
            report: &mut report,
        },
    )?;
    assert_eq!(
        fs::read_to_string(b.path().join("a.txt"))?,
        "test content"
    );
    assert!(!a.path().join("a.txt").exists());
    Ok(())
}
