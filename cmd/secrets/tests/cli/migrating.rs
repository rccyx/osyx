use crate::fixture::{
    BRANCH, EXPIRED, Input, Machine, Outcome, Shim, Text, exists,
    text,
};
use std::fs;

struct Refusal<'a> {
    key: &'a str,
    reason: &'a str,
}

const LOG: &str = "--format=%an|%ae|%ad|%cn|%ce|%cd|%B|%s";

#[test]
fn every_version_moves_to_the_new_key_and_keeps_its_commit() -> Outcome
{
    let machine = Machine::with_history()?;
    let before = machine.git(&["rev-parse", BRANCH])?;
    let output = machine.migrate(&[&machine.new])?;
    assert!(output.status.success(), "{}", text(&output));
    assert!(text(&output).contains("Moved 4 commits and 3 files"));
    let kept = machine.old_branch();
    assert_eq!(machine.git(&["rev-parse", &kept])?, before);
    assert_eq!(
        machine.git(&["log", "--topo-order", LOG, BRANCH])?,
        machine.git(&["log", "--topo-order", LOG, &kept])?
    );
    assert_eq!(
        machine.git(&["rev-list", "--count", "--merges", BRANCH])?,
        "1"
    );
    for (version, expected) in [
        ("^:vault/mail.gpg", "second"),
        ("^^:vault/mail.gpg", "first"),
        (":vault/wifi.gpg", "side"),
        (":otp/bank.gpg", "stays"),
    ] {
        let (new, key) =
            machine.opened(&format!("{BRANCH}{version}"))?;
        assert_eq!(
            (new.as_str(), key),
            (expected, machine.new.clone())
        );
        let (old, key) =
            machine.opened(&format!("{kept}{version}"))?;
        assert_eq!(
            (old.as_str(), key),
            (expected, machine.old.clone())
        );
    }
    assert_eq!(
        machine.git(&["show", &format!("{BRANCH}^^:.gpg-id")])?,
        machine.new
    );
    _settled(&machine)
}

#[test]
fn a_file_that_never_changed_stays_one_blob() -> Outcome {
    let machine = Machine::with_history()?;
    let output = machine.migrate(&[&machine.new])?;
    assert!(output.status.success(), "{}", text(&output));
    let first = format!("{BRANCH}^^:otp/bank.gpg");
    let last = format!("{BRANCH}:otp/bank.gpg");
    assert_eq!(
        machine.git(&["rev-parse", &first])?,
        machine.git(&["rev-parse", &last])?
    );
    Ok(())
}

#[test]
fn a_file_that_does_not_open_changes_nothing() -> Outcome {
    let machine = Machine::with_history()?;
    machine.write(&Text {
        name: "vault/broken.gpg",
        text: "not encrypted",
    })?;
    machine.commit("broken")?;
    _refused(
        &machine,
        &Refusal {
            key: &machine.new,
            reason: "can't open vault/broken.gpg",
        },
    )
}

#[test]
fn a_file_that_is_not_encrypted_changes_nothing() -> Outcome {
    let machine = Machine::with_history()?;
    machine.write(&Text {
        name: "notes.txt",
        text: "plain",
    })?;
    machine.commit("notes")?;
    _refused(
        &machine,
        &Refusal {
            key: &machine.new,
            reason: "notes.txt in commit",
        },
    )
}

#[test]
fn work_that_is_not_committed_is_refused() -> Outcome {
    let machine = Machine::with_history()?;
    machine.secret(&Text {
        name: "vault/new.gpg",
        text: "new",
    })?;
    _refused(
        &machine,
        &Refusal {
            key: &machine.new,
            reason: "vault/new.gpg isn't committed",
        },
    )?;
    fs::remove_file(machine.file("vault/new.gpg"))?;
    machine.secret(&Text {
        name: "vault/mail.gpg",
        text: "edited",
    })?;
    _refused(
        &machine,
        &Refusal {
            key: &machine.new,
            reason: "vault/mail.gpg isn't committed",
        },
    )
}

#[test]
fn a_key_that_cannot_be_used_is_refused() -> Outcome {
    let machine = Machine::with_history()?;
    let elsewhere = Machine::new()?;
    let public = elsewhere.gpg(&Input {
        args: &["--export", &elsewhere.new],
        bytes: &[],
    })?;
    machine.gpg(&Input {
        args: &["--import"],
        bytes: &public,
    })?;
    let expired = machine.key(EXPIRED)?;
    _refused(
        &machine,
        &Refusal {
            key: &elsewhere.new,
            reason: "can't move to this key",
        },
    )?;
    _refused(
        &machine,
        &Refusal {
            key: &expired,
            reason: "can't move to this key",
        },
    )?;
    _refused(
        &machine,
        &Refusal {
            key: "New",
            reason: "can't move to this key",
        },
    )?;
    _refused(
        &machine,
        &Refusal {
            key: &machine.old,
            reason: "already encrypted for",
        },
    )
}

#[test]
fn a_taken_branch_name_is_refused() -> Outcome {
    let machine = Machine::with_history()?;
    let name = machine.old_branch();
    let first = format!("{BRANCH}^");
    machine.git(&["branch", &name, &first])?;
    _refused(
        &machine,
        &Refusal {
            key: &machine.new,
            reason: "already a branch called",
        },
    )
}

#[test]
fn a_folder_without_a_branch_is_refused() -> Outcome {
    let machine = Machine::with_history()?;
    machine.git(&["checkout", "--quiet", "--detach"])?;
    let output = machine.migrate(&[&machine.new])?;
    assert!(text(&output).contains("no branch checked out"));
    fs::remove_dir_all(machine.file(".git"))?;
    let output = machine.migrate(&[&machine.new])?;
    assert!(text(&output).contains("isn't a Git repository"));
    assert!(exists(&machine.file(".gpg-id")));
    Ok(())
}

#[test]
fn a_new_commit_during_the_run_stops_the_switch() -> Outcome {
    let machine = Machine::with_history()?;
    machine.shim(&Shim {
        program: "git",
        when: "*update-ref\\ --stdin",
        script: "$real commit --quiet --allow-empty -m late",
    })?;
    let output = machine.migrate(&[&machine.new])?;
    assert!(!output.status.success());
    assert!(text(&output).contains("can't switch trunk"));
    machine.unshim("git")?;
    assert_eq!(
        machine.git(&["log", "-1", "--format=%s", BRANCH])?,
        "late"
    );
    _untouched(&machine)
}

#[test]
fn ctrl_c_puts_the_key_back() -> Outcome {
    let machine = Machine::with_history()?;
    machine.shim(&Shim {
        program: "gpg",
        when: "*--decrypt*",
        script: "[ -e .gpg-id ] || kill -INT $$ $PPID",
    })?;
    let before = machine.git(&["rev-parse", BRANCH])?;
    let output = machine.migrate(&[&machine.new])?;
    assert!(!output.status.success());
    assert!(
        text(&output).contains("stopped, nothing changed"),
        "{}",
        text(&output)
    );
    assert_eq!(machine.git(&["rev-parse", BRANCH])?, before);
    _untouched(&machine)
}

#[test]
fn a_run_killed_before_the_switch_works_again() -> Outcome {
    let machine = Machine::with_history()?;
    machine.shim(&Shim {
        program: "git",
        when: "*update-ref\\ --stdin",
        script: "kill -9 $PPID\nexit 1",
    })?;
    let output = machine.migrate(&[&machine.new])?;
    assert!(!output.status.success());
    assert!(!exists(&machine.file(".gpg-id")));
    machine.unshim("git")?;
    let output = machine.migrate(&[&machine.new])?;
    assert!(output.status.success(), "{}", text(&output));
    _settled(&machine)
}

#[test]
fn a_run_killed_after_the_switch_finishes() -> Outcome {
    for (when, script) in [
        (
            "*update-ref\\ --stdin",
            "$real \"$@\"\nkill -9 $PPID\nexit 1",
        ),
        (
            "*read-tree*",
            "[ -n \"$GIT_INDEX_FILE\" ] || { kill -9 $PPID; exit 1; }",
        ),
    ] {
        let machine = Machine::with_history()?;
        machine.shim(&Shim {
            program: "git",
            when,
            script,
        })?;
        let output = machine.migrate(&[&machine.new])?;
        assert!(!output.status.success());
        assert!(!exists(&machine.file(".gpg-id")));
        machine.unshim("git")?;
        let switched = machine.git(&["rev-parse", BRANCH])?;
        let output = machine.migrate(&[&machine.new])?;
        assert!(output.status.success(), "{}", text(&output));
        assert!(text(&output).contains(&machine.old_branch()));
        assert_eq!(machine.git(&["rev-parse", BRANCH])?, switched);
        _settled(&machine)?;
    }
    Ok(())
}

fn _refused(machine: &Machine, refusal: &Refusal<'_>) -> Outcome {
    let Refusal { key, reason } = *refusal;
    let before = machine.git(&["rev-parse", BRANCH])?;
    let output = machine.migrate(&[key])?;
    assert!(!output.status.success());
    assert!(text(&output).contains(reason), "{}", text(&output));
    assert_eq!(machine.git(&["rev-parse", BRANCH])?, before);
    if reason.contains("branch") {
        return Ok(());
    }
    _untouched(machine)
}

fn _untouched(machine: &Machine) -> Outcome {
    assert_eq!(
        fs::read_to_string(machine.file(".gpg-id"))?.trim(),
        machine.old
    );
    assert_eq!(
        machine.git(&["for-each-ref", "--format=%(refname)"])?,
        format!("refs/heads/{BRANCH}")
    );
    Ok(())
}

// the folder is exactly the branch, and nothing is left to finish
fn _settled(machine: &Machine) -> Outcome {
    assert_eq!(machine.git(&["status", "--porcelain"])?, "");
    assert_eq!(
        fs::read_to_string(machine.file(".gpg-id"))?.trim(),
        machine.new
    );
    assert_eq!(
        machine.git(&["for-each-ref", "refs/secrets-migrate"])?,
        ""
    );
    Ok(())
}
