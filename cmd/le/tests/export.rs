use std::{
    env,
    error::Error,
    fs,
    path::Path,
    process::{Command, Output},
};

type Outcome<T = ()> = Result<T, Box<dyn Error>>;

#[derive(Clone, Copy)]
struct Script<'a> {
    source: &'a str,
    script: &'a str,
}

const BINARY: &str = env!("CARGO_BIN_EXE_le");

#[test]
fn direct_load_exports_literal_values_without_a_tty() -> Outcome {
    let fixture = tempfile::tempdir()?;
    let source = r#"FIRST='$(touch executed)'
MULTI="spaced unicode é

"
EMPTY=
export READY=yes
"#;
    let output = _bash(
        fixture.path(),
        Script {
            source,
            script: r#"
        set -x
        le .env
        exec bash -c 'printf "%s\0" "$FIRST" "$MULTI" "$EMPTY" "$READY"'
    "#,
        },
    )?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        output.stdout,
        "$(touch executed)\0spaced unicode é\n\n\0\0yes\0".as_bytes()
    );
    assert!(!fixture.path().join("executed").exists());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("le: loaded 4 variables from \".env\"\n")
    );
    assert!(!stderr.contains("unicode"));
    Ok(())
}

#[test]
fn empty_file_reports_zero_exports() -> Outcome {
    let fixture = tempfile::tempdir()?;
    let output = _bash(
        fixture.path(),
        Script {
            source: "# empty\n",
            script: "le .env",
        },
    )?;
    assert!(output.status.success());
    assert!(output.stdout.is_empty());
    assert_eq!(
        output.stderr,
        b"le: loaded 0 variables from \".env\"\n"
    );
    Ok(())
}

#[test]
fn malformed_file_keeps_the_current_environment() -> Outcome {
    let fixture = tempfile::tempdir()?;
    let output = _bash(
        fixture.path(),
        Script {
            source: "FIRST=new\nBAD=\"unterminated\n",
            script: r#"
        export FIRST=old
        if le .env; then exit 2; fi
        printf '%s' "$FIRST"
    "#,
        },
    )?;
    assert!(output.status.success());
    assert_eq!(output.stdout, b"old");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains(".env:2:"));
    assert!(!stderr.contains("le: loaded"));
    Ok(())
}

#[test]
fn integer_shell_variable_is_rejected_before_exports() -> Outcome {
    let fixture = tempfile::tempdir()?;
    let output = _bash(
        fixture.path(),
        Script {
            source: "FIRST=new\nNUMBER='x[$(touch executed)]'\n",
            script: r#"
        export FIRST=old
        declare -i NUMBER=7
        if le .env; then exit 2; fi
        printf '%s\0' "$FIRST" "$NUMBER"
    "#,
        },
    )?;
    assert!(output.status.success());
    assert_eq!(output.stdout, b"old\x007\0");
    assert!(!fixture.path().join("executed").exists());
    assert!(
        !String::from_utf8_lossy(&output.stderr)
            .contains("le: loaded")
    );
    Ok(())
}

fn _bash(root: &Path, script: Script<'_>) -> Outcome<Output> {
    let Script { source, script } = script;
    fs::write(root.join(".env"), source)?;
    let directory = Path::new(BINARY)
        .parent()
        .ok_or("can't locate the le binary")?;
    let path = env::var_os("PATH").unwrap_or_default();
    let path = env::join_paths(
        std::iter::once(directory.to_owned())
            .chain(env::split_paths(&path)),
    )?;
    Ok(Command::new("bash")
        .args([
            "--noprofile",
            "--norc",
            "-c",
            &format!(
                "source <(command le --shell-init bash)\n{script}"
            ),
        ])
        .env("PATH", path)
        .current_dir(root)
        .output()?)
}
