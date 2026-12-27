use super::{Action, Args, Security};
use crate::model;
use clap::{CommandFactory, Parser};

type Outcome = Result<(), Box<dyn std::error::Error>>;

#[test]
fn clap_command_tree_is_consistent() {
    Args::command().debug_assert();
}

#[test]
fn explicit_interface_is_global_and_hidden_join_is_unambiguous()
-> Outcome {
    let args = Args::try_parse_from([
        "net", "connect", "Hidden", "--hidden", "--device", "wlan1",
    ])?;
    assert_eq!(args.device.as_deref(), Some("wlan1"));
    let hidden = matches!(
        args.command,
        Some(Action::Connect { ssid, hidden: true, security: None })
            if ssid == "Hidden"
    );
    assert!(hidden);
    Ok(())
}

#[test]
fn password_is_not_a_command_line_option() {
    assert!(
        Args::try_parse_from([
            "net",
            "connect",
            "Home",
            "--password",
            "secret"
        ])
        .is_err()
    );
}

#[test]
fn saved_network_security_can_disambiguate_an_ssid() -> Outcome {
    let args = Args::try_parse_from([
        "net",
        "forget",
        "Home",
        "--security",
        "8021x",
        "--yes",
    ])?;
    assert!(matches!(
        args.command,
        Some(Action::Forget {
            security: Some(Security::Enterprise),
            yes: true,
            ..
        })
    ));
    Ok(())
}

#[test]
fn security_flags_map_onto_model_security() {
    for (flag, expected) in [
        (Security::Open, model::Security::Open),
        (Security::Psk, model::Security::Psk),
        (Security::Enterprise, model::Security::Enterprise),
        (Security::Wep, model::Security::Wep),
        (Security::Owe, model::Security::Owe),
    ] {
        assert_eq!(model::Security::from(flag), expected);
    }
}
