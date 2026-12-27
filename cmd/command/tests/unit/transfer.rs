use super::{Choice, Operation, Plan, Request};
use std::{fs, os::unix::fs::symlink, path::Path};

type Outcome<T = ()> = Result<T, Box<dyn std::error::Error>>;

#[derive(Clone, Copy)]
struct Destination<'a> {
    destination: &'a Path,
    operation: Operation,
}

fn plan(source: &Path, target: Destination<'_>) -> Outcome<Plan> {
    let Destination {
        destination,
        operation,
    } = target;
    Ok(Plan::prepare(Request {
        operation,
        sources: vec![source.to_path_buf()],
        destination: (operation != Operation::Remove)
            .then(|| destination.to_path_buf()),
    })?)
}

#[test]
fn directory_copy_and_move_include_ignored_files_and_preserve_symlinks()
-> Outcome {
    for operation in [Operation::Copy, Operation::Move] {
        let root = tempfile::tempdir()?;
        let source = root.path().join("source");
        let destination = root.path().join("destination");
        fs::create_dir_all(source.join("nested"))?;
        fs::create_dir(&destination)?;
        fs::write(source.join(".gitignore"), "ignored\n")?;
        fs::write(source.join("ignored"), "included")?;
        fs::write(source.join("nested/file"), "contents")?;
        symlink("nested/file", source.join("link"))?;
        plan(
            &source,
            Destination {
                destination: &destination,
                operation,
            },
        )?
        .execute(|_| {})?;
        assert_eq!(
            fs::read_to_string(destination.join("source/ignored"))?,
            "included"
        );
        assert_eq!(
            fs::read_link(destination.join("source/link"))?,
            Path::new("nested/file")
        );
        assert_eq!(source.exists(), operation == Operation::Copy);
    }
    Ok(())
}

#[test]
fn existing_destination_requires_a_decision_and_skip_preserves_both_files()
-> Outcome {
    let root = tempfile::tempdir()?;
    let destination = root.path().join("destination");
    fs::create_dir(&destination)?;
    let source = root.path().join("file");
    fs::write(&source, "source")?;
    fs::write(destination.join("file"), "existing")?;
    let mut plan = plan(
        &source,
        Destination {
            destination: &destination,
            operation: Operation::Move,
        },
    )?;
    assert!(!plan.resolved());
    assert!(plan.execute(|_| {}).is_err());
    plan.entries.first_mut().ok_or("entry missing")?.choice =
        Choice::Skip;
    assert_eq!(plan.execute(|_| {})?, 0);
    assert_eq!(fs::read_to_string(&source)?, "source");
    assert_eq!(
        fs::read_to_string(destination.join("file"))?,
        "existing"
    );
    Ok(())
}

#[test]
fn approved_directory_merge_overwrites_matching_files_and_keeps_unrelated_files()
-> Outcome {
    for operation in [Operation::Copy, Operation::Move] {
        let root = tempfile::tempdir()?;
        let source = root.path().join("source");
        let destination = root.path().join("destination");
        fs::create_dir(&source)?;
        fs::create_dir_all(destination.join("source"))?;
        fs::write(source.join("same"), "new")?;
        fs::write(destination.join("source/same"), "old")?;
        fs::write(destination.join("source/other"), "keep")?;
        let mut plan = plan(
            &source,
            Destination {
                destination: &destination,
                operation,
            },
        )?;
        plan.entries.first_mut().ok_or("entry missing")?.choice =
            Choice::Replace;
        plan.execute(|_| {})?;
        assert_eq!(
            fs::read_to_string(destination.join("source/same"))?,
            "new"
        );
        assert_eq!(
            fs::read_to_string(destination.join("source/other"))?,
            "keep"
        );
        assert_eq!(source.exists(), operation == Operation::Copy);
    }
    Ok(())
}

#[test]
fn removal_deletes_symlink_without_following_it() -> Outcome {
    let root = tempfile::tempdir()?;
    let target = root.path().join("target");
    fs::create_dir(&target)?;
    fs::write(target.join("file"), "keep")?;
    let link = root.path().join("link");
    symlink(&target, &link)?;
    plan(
        &link,
        Destination {
            destination: root.path(),
            operation: Operation::Remove,
        },
    )?
    .execute(|_| {})?;
    assert!(fs::symlink_metadata(link).is_err());
    assert_eq!(fs::read_to_string(target.join("file"))?, "keep");
    Ok(())
}

#[test]
fn source_cannot_be_copied_into_itself() -> Outcome {
    let root = tempfile::tempdir()?;
    fs::create_dir(root.path().join("nested"))?;
    assert!(
        plan(
            root.path(),
            Destination {
                destination: &root.path().join("nested"),
                operation: Operation::Copy
            }
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn move_file_removes_source_after_transfer() -> Outcome {
    let root = tempfile::tempdir()?;
    let source = root.path().join("file");
    let destination = root.path().join("destination");
    fs::create_dir(&destination)?;
    fs::write(&source, "contents")?;
    let plan = plan(
        &source,
        Destination {
            destination: &destination,
            operation: Operation::Move,
        },
    )?;
    assert_eq!(plan.execute(|_| {})?, 1);
    assert!(!source.exists());
    assert_eq!(
        fs::read_to_string(destination.join("file"))?,
        "contents"
    );
    Ok(())
}

#[test]
fn approved_move_replaces_file_and_removes_source() -> Outcome {
    let root = tempfile::tempdir()?;
    let source = root.path().join("file");
    let destination = root.path().join("destination");
    fs::create_dir(&destination)?;
    fs::write(&source, "new")?;
    fs::write(destination.join("file"), "old")?;
    let mut plan = plan(
        &source,
        Destination {
            destination: &destination,
            operation: Operation::Move,
        },
    )?;
    plan.entries.first_mut().ok_or("entry missing")?.choice =
        Choice::Replace;
    assert_eq!(plan.execute(|_| {})?, 1);
    assert!(!source.exists());
    assert_eq!(fs::read_to_string(destination.join("file"))?, "new");
    Ok(())
}

#[test]
fn move_rejects_destination_created_after_review() -> Outcome {
    let root = tempfile::tempdir()?;
    let source = root.path().join("file");
    let destination = root.path().join("destination");
    let target = destination.join("file");
    fs::create_dir(&destination)?;
    fs::write(&source, "source")?;
    let plan = plan(
        &source,
        Destination {
            destination: &destination,
            operation: Operation::Move,
        },
    )?;
    fs::write(&target, "existing")?;
    assert!(plan.execute(|_| {}).is_err());
    assert_eq!(fs::read_to_string(&source)?, "source");
    assert_eq!(fs::read_to_string(&target)?, "existing");
    Ok(())
}

#[test]
fn move_preserves_dangling_symlink() -> Outcome {
    let root = tempfile::tempdir()?;
    let source = root.path().join("link");
    let destination = root.path().join("destination");
    fs::create_dir(&destination)?;
    symlink("missing", &source)?;
    assert_eq!(
        plan(
            &source,
            Destination {
                destination: &destination,
                operation: Operation::Move,
            },
        )?
        .execute(|_| {})?,
        1
    );
    assert!(fs::symlink_metadata(&source).is_err());
    assert_eq!(
        fs::read_link(destination.join("link"))?,
        Path::new("missing")
    );
    Ok(())
}

#[test]
fn move_rejects_ancestor_target() -> Outcome {
    let root = tempfile::tempdir()?;
    let source = root.path().join("dir/nested/dir");
    fs::create_dir_all(&source)?;
    assert!(
        plan(
            &source,
            Destination {
                destination: root.path(),
                operation: Operation::Move,
            },
        )
        .is_err()
    );
    assert!(source.is_dir());
    Ok(())
}

#[test]
fn move_rejects_hard_link_alias_of_source() -> Outcome {
    let root = tempfile::tempdir()?;
    let source = root.path().join("file");
    let destination = root.path().join("destination");
    let target = destination.join("file");
    fs::create_dir(&destination)?;
    fs::write(&source, "contents")?;
    fs::hard_link(&source, &target)?;
    let mut plan = plan(
        &source,
        Destination {
            destination: &destination,
            operation: Operation::Move,
        },
    )?;
    plan.entries.first_mut().ok_or("entry missing")?.choice =
        Choice::Replace;
    assert!(plan.execute(|_| {}).is_err());
    assert_eq!(fs::read_to_string(&source)?, "contents");
    assert_eq!(fs::read_to_string(&target)?, "contents");
    Ok(())
}
