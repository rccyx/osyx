use super::{Error, config};

const KEY: &str = "yAnz5TF+lXXJte14tji3zlMNq+hd2rYUIgJBgB3fBmk=";

const OTHER_KEY: &str =
    "xTIBA5rboUvnH4htodjb6e697QjLERt1NAB4mZqp8Dg=";

fn _sample() -> String {
    format!(
        "[Interface]\nPrivateKey = {KEY}\nAddress = 10.2.0.2/32\nDNS = 10.2.0.1\n\n[Peer]\n# RO#14\nPublicKey = {OTHER_KEY}\nAllowedIPs = 0.0.0.0/0, ::/0\nEndpoint = 185.159.158.1:51820\n"
    )
}

#[test]
fn accepts_a_provider_configuration() {
    assert!(config(_sample().as_bytes()).is_ok());
}

#[test]
fn accepts_crlf_line_endings() {
    let candidate = _sample().replace('\n', "\r\n");
    assert!(config(candidate.as_bytes()).is_ok());
}

#[test]
fn rejects_hooks_and_save_config_with_their_line() {
    for key in
        ["PreUp", "PostUp", "PreDown", "PostDown", "SaveConfig"]
    {
        let candidate = _sample().replace(
            "[Peer]",
            &format!("{key} = touch /tmp/owned\n[Peer]"),
        );
        assert!(
            matches!(
                config(candidate.as_bytes()),
                Err(Error::Directive { line: 6, key: ref found, .. }) if found == key
            ),
            "accepted {key}"
        );
    }
}

#[test]
fn rejects_a_second_private_key() {
    let candidate = _sample()
        .replace("Address", &format!("PrivateKey = {KEY}\nAddress"));
    assert!(matches!(
        config(candidate.as_bytes()),
        Err(Error::PrivateKey)
    ));
}

#[test]
fn rejects_a_peer_without_its_own_public_key() {
    let candidate =
        format!("{}[Peer]\nAllowedIPs = 10.0.0.0/8\n", _sample());
    assert!(matches!(
        config(candidate.as_bytes()),
        Err(Error::PublicKey)
    ));
}

#[test]
fn rejects_an_injected_endpoint_value() {
    let candidate = _sample()
        .replace("185.159.158.1:51820", "185.159.158.1:51820;reboot");
    assert!(matches!(
        config(candidate.as_bytes()),
        Err(Error::Value { line: 10, .. })
    ));
}

#[test]
fn rejects_a_peer_before_the_interface() {
    let candidate = format!("[Peer]\nPublicKey = {KEY}\n");
    assert!(matches!(
        config(candidate.as_bytes()),
        Err(Error::Peer { line: 1 })
    ));
}

#[test]
fn rejects_keys_that_are_not_32_bytes() {
    let candidate = _sample().replace(KEY, "AAAA");
    assert!(matches!(
        config(candidate.as_bytes()),
        Err(Error::Value { line: 2, .. })
    ));
}

#[test]
fn rejects_empty_input() {
    assert!(matches!(config(b""), Err(Error::Empty)));
}
