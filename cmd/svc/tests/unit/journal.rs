use super::{Entry, Query};
use crate::model::Scope;
use std::error::Error;

type Outcome = Result<(), Box<dyn Error>>;

#[test]
fn preserves_binary_journal_message() -> Outcome {
    let entry = Entry::parse(
        r#"{"MESSAGE":[65,66],"PRIORITY":"3","__REALTIME_TIMESTAMP":"1000000"}"#,
    )?;
    assert_eq!(entry.message, "AB");
    assert_eq!(entry.priority, "ERROR");
    Ok(())
}

#[test]
fn journal_scope_and_filters_are_native_arguments() {
    let query = Query {
        unit: Some("reminders".into()),
        follow: true,
        boot: Some("-1".into()),
        lines: 20,
        ..Query::default()
    };
    assert_eq!(
        query.args(Scope::User),
        [
            "--no-pager",
            "--user",
            "--lines=20",
            "--unit=reminders.service",
            "--boot=-1",
            "--follow"
        ]
    );
}
