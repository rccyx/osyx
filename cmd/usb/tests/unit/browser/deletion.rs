use super::{Control, DeleteRequest, delete, plan_delete};
use std::{
    error::Error,
    fs::{self, File},
    os::unix::fs::symlink,
    sync::atomic::AtomicBool,
};

type Outcome = Result<(), Box<dyn Error>>;

#[test]
fn deletes_only_reviewed_tree_and_leaves_symlink_target() -> Outcome {
    let root = tempfile::tempdir()?;
    let outside = tempfile::tempdir()?;
    fs::create_dir_all(root.path().join("folder/nested"))?;
    fs::write(root.path().join("folder/nested/file"), b"delete")?;
    fs::write(root.path().join("selected"), b"delete")?;
    fs::write(root.path().join("keep"), b"keep")?;
    fs::write(outside.path().join("keep"), b"outside")?;
    symlink(outside.path(), root.path().join("folder/link"))?;
    let dir = File::open(root.path())?;
    let plan =
        plan_delete(&dir, vec!["folder".into(), "selected".into()])?;
    let cancel = AtomicBool::new(false);
    let removed = delete(
        &[DeleteRequest { dir, plan }],
        &mut Control {
            cancel: &cancel,
            report: &mut |_| {},
        },
    )?;
    assert_eq!(removed, 5);
    assert!(!root.path().join("folder").exists());
    assert!(!root.path().join("selected").exists());
    assert_eq!(fs::read(root.path().join("keep"))?, b"keep");
    assert_eq!(fs::read(outside.path().join("keep"))?, b"outside");
    Ok(())
}

#[test]
fn changed_selection_aborts_before_any_deletion() -> Outcome {
    let root = tempfile::tempdir()?;
    fs::write(root.path().join("a"), b"a")?;
    fs::write(root.path().join("b"), b"b")?;
    let dir = File::open(root.path())?;
    let plan = plan_delete(&dir, vec!["a".into(), "b".into()])?;
    fs::rename(root.path().join("b"), root.path().join("old"))?;
    fs::write(root.path().join("b"), b"replacement")?;
    let cancel = AtomicBool::new(false);
    let removed = delete(
        &[DeleteRequest { dir, plan }],
        &mut Control {
            cancel: &cancel,
            report: &mut |_| {},
        },
    );
    assert!(removed.is_err());
    assert_eq!(fs::read(root.path().join("a"))?, b"a");
    assert_eq!(fs::read(root.path().join("b"))?, b"replacement");
    Ok(())
}

#[test]
fn canceled_delete_leaves_files_intact() -> Outcome {
    let root = tempfile::tempdir()?;
    fs::write(root.path().join("a"), b"keep")?;
    let dir = File::open(root.path())?;
    let plan = plan_delete(&dir, vec!["a".into()])?;
    let cancel = AtomicBool::new(true);
    let removed = delete(
        &[DeleteRequest { dir, plan }],
        &mut Control {
            cancel: &cancel,
            report: &mut |_| {},
        },
    );
    assert!(removed.is_err());
    assert_eq!(fs::read(root.path().join("a"))?, b"keep");
    Ok(())
}

#[test]
fn rejects_parent_and_root_selection() -> Outcome {
    let root = tempfile::tempdir()?;
    let dir = File::open(root.path())?;
    assert!(plan_delete(&dir, vec!["..".into()]).is_err());
    assert!(plan_delete(&dir, vec!["/".into()]).is_err());
    Ok(())
}
