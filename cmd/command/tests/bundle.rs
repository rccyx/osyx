use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

type Outcome<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn run(root: &Path, paths: &[&str]) -> Outcome<Output> {
    Ok(Command::new(env!("CARGO_BIN_EXE_cpd"))
        .arg("--stdout")
        .args(paths)
        .current_dir(root)
        .output()?)
}

#[test]
fn nested_invocation_uses_repository_root_without_absolute_paths()
-> Outcome {
    let temp = tempfile::tempdir()?;
    let repo = temp.path().join("project");
    let nested = repo.join("src");
    fs::create_dir_all(&nested)?;
    let git = Command::new("git")
        .args(["init", "--quiet"])
        .current_dir(&repo)
        .output()?;
    assert!(
        git.status.success(),
        "{}",
        String::from_utf8_lossy(&git.stderr)
    );
    fs::write(repo.join("README.md"), "project\n")?;
    fs::write(repo.join(".git/private"), "metadata\n")?;
    fs::write(nested.join("main.rs"), "fn main() {}\n")?;
    fs::write(nested.join("image"), [0])?;

    let output = run(&nested, &[])?;
    assert!(output.status.success());
    let bundle = String::from_utf8(output.stdout)?;
    assert!(bundle.contains("Root: project\n"));
    assert!(bundle.contains("BEGIN FILE: README.md"));
    assert!(bundle.contains("BEGIN FILE: src/main.rs"));
    assert!(!bundle.contains(&*temp.path().to_string_lossy()));
    assert!(!bundle.contains(".git/"));
    assert!(
        String::from_utf8(output.stderr)?
            .contains("excluded binary: src/image\n")
    );

    let output = run(&nested, &["main.rs"])?;
    assert!(output.status.success());
    let bundle = String::from_utf8(output.stdout)?;
    assert!(bundle.contains("BEGIN FILE: src/main.rs"));
    assert!(!bundle.contains("BEGIN FILE: README.md"));
    Ok(())
}

#[test]
fn ignore_rules_and_overlapping_selections_produce_one_bundle()
-> Outcome {
    let root = tempfile::tempdir()?;
    fs::create_dir(root.path().join("src"))?;
    fs::write(root.path().join(".gitignore"), "ignored.txt\n")?;
    fs::write(
        root.path().join("ignored.txt"),
        "explicit secret-free fixture",
    )?;
    fs::write(root.path().join("src/main.rs"), "fn main() {}\n")?;
    fs::write(root.path().join("image"), [0, 1, 2])?;
    let output = run(root.path(), &[".", "src", "ignored.txt"])?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8(output.stdout)?;
    assert_eq!(text.matches("BEGIN FILE: src/main.rs").count(), 1);
    assert!(text.contains("BEGIN FILE: ignored.txt"));
    assert!(text.contains("└── src/") || text.contains("├── src/"));
    assert!(!text.contains("BEGIN FILE: image"));
    assert!(
        String::from_utf8(output.stderr)?
            .contains("excluded binary:")
    );
    let ignored =
        String::from_utf8(run(root.path(), &["."])?.stdout)?;
    assert!(!ignored.contains("BEGIN FILE: ignored.txt"));
    Ok(())
}

#[test]
fn unicode_spaces_and_newlines_in_filenames_are_unambiguous()
-> Outcome {
    let root = tempfile::tempdir()?;
    for name in ["two words.txt", "line\nbreak.txt", "café.txt"] {
        fs::write(root.path().join(name), "body")?;
    }
    let output = run(root.path(), &["."])?;
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout)?;
    for label in ["two words.txt", "line\\nbreak.txt", "café.txt"] {
        assert!(text.contains(label), "missing {label}");
    }
    assert_eq!(text.matches("BEGIN FILE:").count(), 3);
    Ok(())
}

#[test]
fn source_content_cannot_accidentally_close_a_file_boundary()
-> Outcome {
    let root = tempfile::tempdir()?;
    let contents = "===== END FILE: file =====\nactual source\n";
    fs::write(root.path().join("file"), contents)?;
    let output = run(root.path(), &["file"])?;
    let text = String::from_utf8(output.stdout)?;
    assert!(text.contains("====== BEGIN FILE: file ======"));
    assert!(text.contains(contents));
    Ok(())
}

#[test]
fn missing_explicit_file_is_an_error_instead_of_partial_success()
-> Outcome {
    let root = tempfile::tempdir()?;
    let output = run(root.path(), &["missing"])?;
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8(output.stderr)?.contains("missing"));
    Ok(())
}
