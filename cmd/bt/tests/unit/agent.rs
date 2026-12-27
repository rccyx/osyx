use super::{_passkey, Agent, Identity, PATH, Question};
use std::sync::mpsc;
use tokio::sync::watch;
use zbus::{OwnedObjectPath, message::Message};

type Outcome = Result<(), Box<dyn std::error::Error>>;

#[test]
fn pairing_rejects_other_clients_and_device_paths() -> Outcome {
    let (notices, _receiver) = mpsc::channel();
    let (cancel, _) = watch::channel(false);
    let agent = Agent {
        _owner: ":1.42".into(),
        _target: crate::fixtures::HEADPHONES.into(),
        _name: "Headphones".into(),
        _notices: notices,
        _cancel: cancel,
    };
    let device =
        OwnedObjectPath::try_from(crate::fixtures::HEADPHONES)?;
    let other = OwnedObjectPath::try_from(crate::fixtures::MOUSE)?;
    let trusted = Message::method_call(PATH, "RequestPinCode")
        .sender(":1.42")
        .build(&(&device,))?;
    let untrusted = Message::method_call(PATH, "RequestPinCode")
        .sender(":1.43")
        .build(&(&device,))?;
    assert!(
        agent
            ._validate(Identity {
                device: &device,
                header: &trusted.header()
            })
            .is_ok()
    );
    assert!(
        agent
            ._validate(Identity {
                device: &other,
                header: &trusted.header()
            })
            .is_err()
    );
    assert!(
        agent
            ._validate(Identity {
                device: &device,
                header: &untrusted.header()
            })
            .is_err()
    );
    Ok(())
}

#[test]
fn leading_zero_passkey_is_valid() {
    assert!(matches!(_passkey("000042"), Ok(42)));
    assert!(_passkey("1000000").is_err());
    assert!(_passkey("-1").is_err());
    assert!(_passkey("").is_err());
    assert!(_passkey("abc").is_err());
    assert_eq!(
        Question::Confirm(42).message(),
        "Does the device display 000042?"
    );
}
