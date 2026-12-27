use super::state::{OptionRow, Popup, State};
use crate::model::{Action, Target};
use ratatui::widgets::ListState;

pub(super) struct ChoiceRows {
    pub(super) title: String,
    pub(super) rows: Vec<OptionRow>,
}

pub(super) fn select(state: &mut State) {
    let Some(controls) = state.selected() else {
        return;
    };
    let target = controls.target;
    let title = controls.label.clone();
    let rows = if target.is_device() {
        [
            ("Make default, keep existing streams", false),
            ("Make default and move existing streams", true),
        ]
        .into_iter()
        .map(|(label, move_streams)| OptionRow {
            label: label.into(),
            available: true,
            action: Action::Default {
                target,
                move_streams,
            },
        })
        .collect()
    } else {
        state
            .snapshot
            .devices(target)
            .iter()
            .map(|device| OptionRow {
                label: device.controls.label.clone(),
                available: true,
                action: Action::Move {
                    stream: target,
                    device: device.controls.target.id(),
                },
            })
            .collect()
    };
    choices(state, ChoiceRows { title, rows });
}

pub(super) fn ports(state: &mut State) {
    let Some(target) = state.selected().map(|c| c.target) else {
        return;
    };
    let Some(device) = state.snapshot.device(target) else {
        return;
    };
    let rows = device
        .ports
        .iter()
        .map(|port| OptionRow {
            label: format!(
                "{}{}",
                port.label,
                if port.active { " · active" } else { "" }
            ),
            available: port.available,
            action: Action::Port(target, port.name.clone()),
        })
        .collect();
    choices(
        state,
        ChoiceRows {
            title: "Ports".into(),
            rows,
        },
    );
}

pub(super) fn profiles(state: &mut State, index: usize) {
    let Some(card) = state.snapshot.cards.get(index) else {
        return;
    };
    let rows = card
        .profiles
        .iter()
        .map(|profile| OptionRow {
            label: format!(
                "{}{}",
                profile.label,
                if profile.active { " · active" } else { "" }
            ),
            available: profile.available,
            action: Action::Profile(card.id, profile.name.clone()),
        })
        .collect();
    choices(
        state,
        ChoiceRows {
            title: format!("{} · profile", card.label),
            rows,
        },
    );
}

pub(super) fn cards(state: &mut State) {
    let card = state
        .selected()
        .and_then(|c| state.snapshot.device(c.target))
        .and_then(|d| d.card);
    let index = card
        .and_then(|id| {
            state.snapshot.cards.iter().position(|card| card.id == id)
        })
        .unwrap_or(0);
    state.popup = Some(Popup::Cards(
        ListState::default().with_selected(Some(index)),
    ));
}

pub(super) fn details(state: &mut State) {
    let Some(controls) = state.selected() else {
        return;
    };
    let target = controls.target;
    let details = if let Some(device) = state.snapshot.device(target)
    {
        device.details.clone()
    } else if let Some(app) = state
        .snapshot
        .applications
        .iter()
        .find(|app| app.controls.target == target)
    {
        format!(
            "{}\nDevice: {}\n{}",
            app.media,
            state.snapshot.destination(app),
            if app.paused { "Paused" } else { "Running" }
        )
    } else {
        String::new()
    };
    state.popup = Some(Popup::Text(format!(
        "{}\n{target}\n\n{details}",
        controls.label
    )));
}

pub(super) fn recording(state: &State) -> Action {
    if state.recording.capturing || state.recording.playing {
        return Action::Stop;
    }
    let name = state
        .selected()
        .filter(|controls| {
            matches!(controls.target, Target::Input(_))
        })
        .and_then(|controls| state.snapshot.device(controls.target))
        .map(|device| device.name.clone());
    Action::Record(name)
}

pub(super) fn choices(
    state: &mut State,
    ChoiceRows { title, rows }: ChoiceRows,
) {
    if rows.is_empty() {
        state.message(Ok("No options available".into()));
        return;
    }
    state.popup = Some(Popup::Choices {
        title,
        rows,
        selection: ListState::default().with_selected(Some(0)),
    });
}
