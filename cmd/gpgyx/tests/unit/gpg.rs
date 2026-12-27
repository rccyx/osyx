use super::{Error, Gpg, Status};
use std::{
    os::unix::process::ExitStatusExt, process::ExitStatus,
    sync::atomic::AtomicBool,
};

type Outcome = Result<(), Box<dyn std::error::Error>>;

// gpg reports exit code 2 for most failures, the raw wait status is
// shifted left by 8
const FAILED: i32 = 2 << 8;

fn _status(text: &str, raw: i32) -> Status {
    Status {
        _text: text.to_owned(),
        _diagnostics: "gpg: decryption failed".to_owned(),
        _exit: ExitStatus::from_raw(raw),
    }
}

#[test]
fn proceed_reports_cancelled_once_the_flag_is_set() {
    let cancel = AtomicBool::new(true);
    let gpg = Gpg::new(super::Credentials::default(), &cancel);
    assert!(matches!(gpg.proceed(), Err(Error::Cancelled)));
}

#[test]
fn proceed_passes_while_running() -> Outcome {
    let cancel = AtomicBool::new(false);
    Gpg::new(super::Credentials::default(), &cancel).proceed()?;
    Ok(())
}

#[test]
fn missing_secret_key_is_named() -> Outcome {
    let records = "[GNUPG:] NO_SECKEY 0123456789ABCDEF\n";
    let checked = _status(records, FAILED).check();
    let Err(Error::MissingKey { key, .. }) = checked else {
        return Err("expected a missing key".into());
    };
    assert_eq!(key, "0123456789ABCDEF");
    Ok(())
}

#[test]
fn wrong_passphrase_on_a_mixed_message_is_a_plain_failure() {
    let records = concat!(
        "[GNUPG:] NO_SECKEY 0123456789ABCDEF\n",
        "[GNUPG:] NEED_PASSPHRASE_SYM 9 3 2\n",
    );
    let checked = _status(records, FAILED).check();
    assert!(matches!(checked, Err(Error::Failed { .. })));
}

#[test]
fn success_ignores_missing_key_records() -> Outcome {
    let records = "[GNUPG:] NO_SECKEY 0123456789ABCDEF\n";
    _status(records, 0).check()?;
    Ok(())
}

#[test]
fn values_reads_only_the_matching_tag() {
    let records = concat!(
        "[GNUPG:] PLAINTEXT 62 0 gpgyx-directory-v1.tar\n",
        "[GNUPG:] DECRYPTION_OKAY\n",
        "noise\n",
    );
    let status = _status(records, 0);
    let plaintext: Vec<_> = status.values("PLAINTEXT").collect();
    assert_eq!(plaintext, ["62 0 gpgyx-directory-v1.tar"]);
    assert_eq!(status.values("DECRYPTION_OKAY").next(), Some(""));
}
