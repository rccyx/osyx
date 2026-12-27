use super::{state::State, view};
use crate::{
    fixture::{Fixture, Supply},
    power,
};
use ::tui::Scene;
use ratatui::{Terminal, backend::TestBackend, buffer::Buffer};
use std::{error::Error, io};

type Outcome = Result<(), Box<dyn Error>>;

fn _fixture() -> io::Result<Fixture> {
    let fixture = Fixture::new()?;
    fixture.supply(Supply {
        id: "pack",
        fields: &[
            ("type", "Battery"),
            ("status", "Charging"),
            ("capacity", "60"),
            ("manufacturer", "Example maker"),
            ("model_name", "Example pack"),
            ("charge_full", "4000000"),
            ("charge_full_design", "5000000"),
        ],
    })?;
    Ok(fixture)
}

fn _draw(state: &State) -> Result<Buffer, Box<dyn Error>> {
    let mut terminal = Terminal::new(TestBackend::new(110, 28))?;
    terminal.draw(|frame| {
        view::draw(
            frame,
            Scene {
                state,
                theme: ::tui::Theme::default(),
            },
        );
    })?;
    Ok(terminal.backend().buffer().clone())
}

fn _text(buffer: &Buffer) -> String {
    buffer
        .content
        .iter()
        .map(ratatui::buffer::Cell::symbol)
        .collect()
}

#[test]
fn dashboard_displays_runtime_hardware_and_metric_capacity() -> Outcome
{
    let fixture = _fixture()?;
    let mut state = State::default();
    state.observe(power::read(fixture.root()));
    let text = _text(&_draw(&state)?);
    for expected in [
        "Example maker",
        "Example pack",
        "4000.0 mAh",
        "80.0 %",
        "60%",
        "Charging",
        "Unavailable",
    ] {
        assert!(text.contains(expected), "missing {expected}");
    }
    Ok(())
}

#[test]
fn charging_animation_moves_without_changing_reported_percentage()
-> Outcome {
    let fixture = _fixture()?;
    let mut state = State::default();
    state.observe(power::read(fixture.root()));
    let first = _draw(&state)?;
    state.tick = 1;
    let second = _draw(&state)?;
    assert_ne!(first, second);
    assert!(
        _text(&first).contains("60%")
            && _text(&second).contains("60%")
    );
    assert!(
        second
            .content
            .iter()
            .any(|cell| cell.fg == ratatui::style::Color::Green)
    );
    Ok(())
}

#[test]
fn machines_without_batteries_render_an_empty_dashboard() -> Outcome {
    let text = _text(&_draw(&State::default())?);
    assert!(text.contains("No batteries detected"));
    Ok(())
}

#[test]
fn selection_survives_refresh_and_handles_battery_removal() -> Outcome
{
    let fixture = _fixture()?;
    fixture.supply(Supply {
        id: "auxiliary",
        fields: &[("type", "Battery")],
    })?;
    let mut state = State::default();
    state.observe(power::read(fixture.root()));
    state.navigate(true);
    state.observe(power::read(fixture.root()));
    assert_eq!(
        state.battery().map(|battery| battery.id.as_str()),
        Some("pack")
    );
    std::fs::remove_dir_all(fixture.root().join("pack"))?;
    state.observe(power::read(fixture.root()));
    assert_eq!(
        state.battery().map(|battery| battery.id.as_str()),
        Some("auxiliary")
    );
    Ok(())
}
