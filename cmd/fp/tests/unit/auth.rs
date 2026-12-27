use super::{_entry, _native_setting, Pam};

#[test]
fn bracketed_control_still_finds_pam_fprintd() {
    let line =
        "auth [success=2 default=ignore] pam_fprintd.so max-tries=1";
    assert!(matches!(_entry(line), Pam::Fingerprint));
}

#[test]
fn optional_auth_with_absolute_module_path_finds_pam_fprintd() {
    let line = "-auth sufficient \
                /usr/lib/x86_64-linux-gnu/security/pam_fprintd.so";
    assert!(matches!(_entry(line), Pam::Fingerprint));
}

#[test]
fn at_include_follows_the_named_service() {
    assert!(matches!(
        _entry("@include common-auth"),
        Pam::Include("common-auth")
    ));
}

#[test]
fn substack_control_follows_the_named_service() {
    assert!(matches!(
        _entry("auth substack system-login"),
        Pam::Include("system-login")
    ));
}

#[test]
fn account_stack_entry_isnt_an_auth_entry() {
    assert!(matches!(
        _entry("account required pam_fprintd.so"),
        Pam::Other
    ));
}

#[test]
fn nested_hyprlock_block_reports_explicit_enable() {
    let config = "auth {\n    fingerprint {\n        \
                  enabled = true # touch to unlock\n    }\n}\n";
    assert_eq!(_native_setting(config), "enabled explicitly");
}

#[test]
fn flat_hyprlock_key_reports_explicit_disable() {
    let config = "auth:fingerprint:enabled = off\n";
    assert_eq!(_native_setting(config), "disabled explicitly");
}

#[test]
fn enabled_key_outside_the_fingerprint_block_is_ignored() {
    let config = "general {\n    enabled = true\n}\n";
    assert_eq!(
        _native_setting(config),
        "no explicit fingerprint setting"
    );
}
