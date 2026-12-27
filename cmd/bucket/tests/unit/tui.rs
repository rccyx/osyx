use super::{
    actions, events,
    state::{Input, Panes, Popup, Side, State},
    transfer, view,
};
use crate::remote::{Deletion, Endpoint, Entry, Location, Remote};
use ::tui::{Scene, Theme};
use aws_sdk_s3::{
    Client,
    config::{Credentials, Region},
    error::BuildError,
    types::ObjectIdentifier,
};
use ratatui::{
    Terminal,
    backend::TestBackend,
    buffer::Cell,
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
};

type Outcome = Result<(), Box<dyn std::error::Error>>;

#[test]
fn invalid_location_keeps_the_bucket_shown_in_the_browser() -> Outcome
{
    let mut state = _state()?;
    state.location = Location {
        bucket: "family".into(),
        key: "photos/".into(),
    };
    let original = state.location.clone();
    let submitted = actions::submit(
        &mut state,
        actions::Form {
            kind: Input::Location,
            value: "s3://other-bucket/missing-slash".into(),
        },
    );
    assert!(submitted.is_err());
    assert_eq!(state.location, original);
    Ok(())
}

#[test]
fn selecting_buckets_downloads_their_roots_instead_of_object_names()
-> Outcome {
    let mut state = _state()?;
    let rows = ["family", "notes"].map(|name| Entry {
        name: name.into(),
        key: name.into(),
        directory: true,
        size: 0,
        modified: String::new(),
        etag: None,
    });
    state.panes.remote.replace(rows.to_vec());
    for key in ["family", "notes"] {
        state.panes.remote.marked.toggle(key.into());
    }
    let sources = transfer::downloads(&state);
    assert_eq!(
        sources,
        ["family", "notes"].map(|name| Location {
            bucket: name.into(),
            key: String::new()
        })
    );
    Ok(())
}

#[test]
fn mismatched_bucket_confirmation_does_not_start_deletion() -> Outcome
{
    let mut state = _state()?;
    state.popup = Some(Popup::Delete {
        plan: _deletion()?,
        value: "DELETE BUCKET wrong-bucket".into(),
    });
    events::handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )?;
    assert!(state.operation.is_none());
    assert!(state.popup.is_some());
    assert!(state.message.contains("nothing deleted"));
    Ok(())
}

#[test]
fn escape_cancels_bucket_deletion_review() -> Outcome {
    let mut state = _state()?;
    state.popup = Some(Popup::Delete {
        plan: _deletion()?,
        value: "DELETE BUCKET family".into(),
    });
    events::handle(
        &mut state,
        KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE),
    )?;
    assert!(state.operation.is_none());
    assert!(state.popup.is_none());
    Ok(())
}

#[test]
fn bucket_deletion_phrase_and_input_remain_visible_in_small_terminal()
-> Outcome {
    let mut state = _state()?;
    let mut plan = _deletion()?;
    for index in 0..40 {
        plan.objects.push(
            ObjectIdentifier::builder()
                .key(format!("photo-{index}.jpg"))
                .build()?,
        );
    }
    state.popup = Some(Popup::Delete {
        plan,
        value: "DELETE BUCKET fam".into(),
    });
    let mut terminal = Terminal::new(TestBackend::new(70, 22))?;
    terminal.draw(|frame| {
        view::draw(
            frame,
            Scene {
                state: &mut state,
                theme: Theme::default(),
            },
        );
    })?;
    let screen = terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(Cell::symbol)
        .collect::<String>();
    assert!(screen.contains("Type DELETE BUCKET family"));
    assert!(screen.contains("> DELETE BUCKET fam"));
    assert!(screen.contains("Enter deletes"));
    Ok(())
}

fn _deletion() -> Result<Deletion, BuildError> {
    Ok(Deletion {
        bucket: "family".into(),
        objects: vec![
            ObjectIdentifier::builder().key("photo.jpg").build()?,
        ],
        uploads: Vec::new(),
        remove_bucket: true,
        confirmation: "DELETE BUCKET family".into(),
    })
}

fn _state() -> Result<State, std::io::Error> {
    let client = Client::from_conf(
        aws_sdk_s3::config::Builder::new()
            .behavior_version_latest()
            .region(Region::new("us-east-1"))
            .endpoint_url("http://127.0.0.1:1")
            .credentials_provider(Credentials::new(
                "local-test",
                "local-test",
                None,
                None,
                "local-test",
            ))
            .build(),
    );
    Ok(State {
        remote: Remote::new(
            client,
            Endpoint {
                label: "local test".into(),
                url: Some("http://127.0.0.1:1".into()),
            },
        ),
        root: std::env::current_dir()?,
        location: Location::default(),
        panes: Panes::default(),
        active: Side::Remote,
        next: None,
        listing: None,
        operation: None,
        task: None,
        finished: None,
        popup: None,
        scroll: 0,
        message: String::new(),
        error: false,
        quitting: false,
    })
}
