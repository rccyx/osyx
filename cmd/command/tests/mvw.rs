use std::process::Command;

type Outcome<T = ()> = Result<T, Box<dyn std::error::Error>>;

#[test]
fn mvw_exposes_filesystem_browser_arguments() -> Outcome {
    let output = Command::new(env!("CARGO_BIN_EXE_mvw"))
        .arg("--help")
        .output()?;
    assert!(output.status.success());
    let help = String::from_utf8(output.stdout)?;
    assert!(help.contains("Starting source directory"));
    assert!(help.contains("Starting destination directory"));
    Ok(())
}
