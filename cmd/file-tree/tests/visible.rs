use std::{
    collections::BTreeSet,
    error::Error,
    fs,
    path::{Path, PathBuf},
};

#[test]
fn _browsing_and_search_respect_gitignore_and_exclude_git_metadata()
-> Result<(), Box<dyn Error>> {
    let temporary = tempfile::tempdir()?;
    let root = temporary.path();
    for directory in [".git", "build", "nested"] {
        fs::create_dir(root.join(directory))?;
    }
    fs::write(
        root.join(".gitignore"),
        "/build/\n*.tmp\n!keep.tmp\n",
    )?;
    fs::write(root.join("nested/.gitignore"), "/private\n")?;
    for file in [
        ".git/index",
        "build/artifact",
        "ignored.tmp",
        "keep.tmp",
        ".visible",
        "nested/.git",
        "nested/private",
        "nested/ignored.tmp",
        "nested/keep.tmp",
    ] {
        fs::write(root.join(file), "")?;
    }

    let nested = [".gitignore", "keep.tmp"];
    assert_eq!(
        _paths(&root.join("nested"), Some(1))?,
        nested.map(PathBuf::from).into()
    );
    assert_eq!(
        _paths(root, Some(1))?,
        [".gitignore", ".visible", "keep.tmp", "nested"]
            .map(PathBuf::from)
            .into()
    );
    assert_eq!(
        _paths(root, None)?,
        [
            ".gitignore",
            ".visible",
            "keep.tmp",
            "nested",
            "nested/.gitignore",
            "nested/keep.tmp",
        ]
        .map(PathBuf::from)
        .into()
    );
    Ok(())
}

fn _paths(
    root: &Path,
    depth: Option<usize>,
) -> Result<BTreeSet<PathBuf>, Box<dyn Error>> {
    file_tree::visible(root, depth)
        .map(|entry| {
            Ok(entry?.path.strip_prefix(root)?.to_path_buf())
        })
        .collect()
}
