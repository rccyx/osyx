use crate::fixture::{BRANCH, Input, Machine, Outcome, Shim, text};

#[test]
fn nothing_is_pushed_without_a_remote() -> Outcome {
    let machine = Machine::with_history()?;
    let output = machine.migrate(&[&machine.new, "--yes"])?;
    assert!(output.status.success(), "{}", text(&output));
    assert!(!text(&output).contains("push"));
    Ok(())
}

#[test]
fn the_old_history_is_pushed_before_the_new_one() -> Outcome {
    let machine = Machine::with_remote()?;
    let before = machine.git(&["rev-parse", BRANCH])?;
    machine.shim(&Shim {
        program: "git",
        when: "*\\ push\\ *",
        script: "echo \"$*\" >>../../pushes",
    })?;
    let output = machine.migrate(&[&machine.new, "--yes"])?;
    assert!(output.status.success(), "{}", text(&output));
    assert!(!text(&output).contains("Push now?"));
    let pushes = std::fs::read_to_string(machine.path("pushes"))?;
    let order: Vec<bool> = pushes
        .lines()
        .map(|line| line.contains("--force-with-lease"))
        .collect();
    assert_eq!(order, [false, true]);
    assert_eq!(_remote(&machine, &machine.old_branch())?, before);
    assert_eq!(
        _remote(&machine, BRANCH)?,
        machine.git(&["rev-parse", BRANCH])?
    );
    Ok(())
}

#[test]
fn the_push_waits_for_a_yes() -> Outcome {
    for (answer, pushed) in
        [("n\n", false), ("", false), ("y\n", true)]
    {
        let machine = Machine::with_remote()?;
        let before = machine.git(&["rev-parse", BRANCH])?;
        let output = machine.answer(&Input {
            args: &[&machine.new],
            bytes: answer.as_bytes(),
        })?;
        assert!(output.status.success(), "{}", text(&output));
        assert!(text(&output).contains("Push now?"));
        assert_eq!(_remote(&machine, BRANCH)? != before, pushed);
    }
    Ok(())
}

#[test]
fn a_commit_somebody_else_pushed_is_never_lost() -> Outcome {
    let machine = Machine::with_remote()?;
    let before = machine.git(&["rev-parse", BRANCH])?;
    let remote = machine.path("remote.git").display().to_string();
    let other = machine.path("other").display().to_string();
    machine
        .git(&["clone", "--quiet", "-b", BRANCH, &remote, &other])?;
    machine.git(&[
        "-C",
        &other,
        "commit",
        "--quiet",
        "--allow-empty",
        "-m",
        "theirs",
    ])?;
    machine.git(&["-C", &other, "push", "--quiet"])?;
    let theirs = _remote(&machine, BRANCH)?;
    let output = machine.migrate(&[&machine.new, "--yes"])?;
    assert!(!output.status.success());
    assert!(text(&output).contains("the push failed"));
    assert_eq!(_remote(&machine, BRANCH)?, theirs);
    assert_eq!(_remote(&machine, &machine.old_branch())?, before);
    assert_ne!(machine.git(&["rev-parse", BRANCH])?, before);
    assert_eq!(
        std::fs::read_to_string(machine.file(".gpg-id"))?.trim(),
        machine.new
    );
    Ok(())
}

#[test]
fn a_remote_that_is_ahead_is_refused_before_anything_moves() -> Outcome
{
    let machine = Machine::with_remote()?;
    let first = format!("{BRANCH}^");
    machine.git(&["reset", "--quiet", "--hard", &first])?;
    let before = machine.git(&["rev-parse", BRANCH])?;
    let output = machine.migrate(&[&machine.new, "--yes"])?;
    assert!(text(&output).contains("pull them first"));
    assert_eq!(machine.git(&["rev-parse", BRANCH])?, before);
    Ok(())
}

fn _remote(machine: &Machine, branch: &str) -> Outcome<String> {
    let remote = machine.path("remote.git").display().to_string();
    machine.git(&["--git-dir", &remote, "rev-parse", branch])
}
