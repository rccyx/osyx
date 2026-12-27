use super::{Event, Scan, Span, lock};
use std::{
    fs,
    os::unix::fs::{MetadataExt, symlink},
};

type Outcome = Result<(), Box<dyn std::error::Error>>;

#[test]
fn real_scan_counts_files_without_following_links_or_double_counting()
-> Outcome {
    let root = tempfile::tempdir()?;
    let outside = tempfile::tempdir()?;
    fs::create_dir(root.path().join("nested"))?;
    fs::write(root.path().join("nested/data"), vec![1; 8192])?;
    fs::hard_link(
        root.path().join("nested/data"),
        root.path().join("alias"),
    )?;
    fs::write(outside.path().join("not-scanned"), b"external")?;
    symlink(outside.path(), root.path().join("link"))?;
    let scan = Scan::start(root.path().to_path_buf());
    _finish(&scan)?;
    let tree = lock(&scan.tree);
    let total = tree.node(0).ok_or("root missing")?;
    assert_eq!(total.files, 2);
    assert_eq!(tree.count(), 5);
    let mut expected = 0_u64;
    for path in [
        root.path().to_path_buf(),
        root.path().join("nested"),
        root.path().join("nested/data"),
        root.path().join("link"),
    ] {
        let blocks = fs::symlink_metadata(path)?.blocks();
        expected =
            expected.saturating_add(blocks.saturating_mul(512));
    }
    assert_eq!(total.allocated, expected);
    let link = fs::symlink_metadata(root.path().join("link"))?.len();
    assert_eq!(total.apparent, 16384_u64.saturating_add(link));
    drop(tree);
    Ok(())
}

#[test]
fn nodes_rebuild_their_full_path() -> Outcome {
    let root = tempfile::tempdir()?;
    fs::create_dir(root.path().join("nested"))?;
    fs::write(root.path().join("nested/data"), b"x")?;
    let scan = Scan::start(root.path().canonicalize()?);
    _finish(&scan)?;
    let tree = lock(&scan.tree);
    let nested = *tree.children(0).first().ok_or("nested missing")?;
    let data =
        *tree.children(nested).first().ok_or("data missing")?;
    let full = tree.path(data);
    let relative = tree.relative(&Span {
        index: data,
        base: Some(0),
    });
    drop(tree);
    assert_eq!(full, root.path().canonicalize()?.join("nested/data"));
    assert_eq!(relative, std::path::Path::new("nested/data"));
    Ok(())
}

// any error ends the scan for these fixtures, they're all readable
fn _finish(scan: &Scan) -> Outcome {
    match scan.events.recv()? {
        Event::Finished => Ok(()),
        Event::Failed(error) | Event::Unreadable(error) => {
            Err(error.into())
        }
    }
}
