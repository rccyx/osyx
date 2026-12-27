use super::{
    Tab, draw,
    rows::{_rows, _selection, Rows, Selection},
};
use crate::fixtures;
use ratatui::{Terminal, backend::TestBackend, widgets::List};
use std::collections::HashSet;
use tui::{Scene, Theme};

type Outcome = Result<(), Box<dyn std::error::Error>>;

#[test]
fn tabs_keep_connected_and_saved_devices_separate_from_other_adapter()
-> Outcome {
    let snapshot = fixtures::snapshot()?;
    let nearby = HashSet::new();
    let rows = _rows(
        &snapshot,
        Rows {
            adapter: Some(fixtures::PRIMARY),
            tab: Tab::Devices,
            nearby: &nearby,
        },
    );
    let paths: Vec<_> =
        rows.iter().map(|d| d.target.path.as_str()).collect();
    assert_eq!(
        paths,
        vec![fixtures::HEADPHONES, fixtures::MOUSE, fixtures::NEARBY]
    );
    let saved = _rows(
        &snapshot,
        Rows {
            adapter: Some(fixtures::PRIMARY),
            tab: Tab::Saved,
            nearby: &nearby,
        },
    );
    let saved_paths: Vec<_> =
        saved.iter().map(|d| d.target.path.as_str()).collect();
    assert_eq!(
        saved_paths,
        vec![fixtures::HEADPHONES, fixtures::MOUSE, fixtures::SAVED]
    );
    Ok(())
}

#[test]
fn selection_survives_reordering_and_clamps_when_device_disappears()
-> Outcome {
    let snapshot = fixtures::snapshot()?;
    let mut rows: Vec<_> = snapshot.devices.iter().collect();
    rows.reverse();
    let index = _selection(
        &rows,
        Selection {
            previous: Some(fixtures::MOUSE),
            index: Some(0),
        },
    )
    .ok_or("selection")?;
    assert_eq!(
        rows.get(index).ok_or("selected device")?.target.path,
        fixtures::MOUSE
    );
    assert_eq!(
        _selection(
            &[],
            Selection {
                previous: Some(fixtures::MOUSE),
                index: Some(5)
            }
        ),
        None
    );
    assert_eq!(
        _selection(
            &rows,
            Selection {
                previous: Some("missing"),
                index: Some(99)
            }
        ),
        rows.len().checked_sub(1)
    );
    Ok(())
}

#[test]
fn device_list_renders_real_battery_and_nearby_groups() -> Outcome {
    let snapshot = fixtures::snapshot()?;
    let nearby = HashSet::new();
    let rows = _rows(
        &snapshot,
        Rows {
            adapter: Some(fixtures::PRIMARY),
            tab: Tab::Devices,
            nearby: &nearby,
        },
    );
    let mut terminal = Terminal::new(TestBackend::new(60, 14))?;
    terminal.draw(|frame| {
        frame.render_widget(
            List::new(draw::_items(
                &rows,
                Scene {
                    state: Tab::Devices,
                    theme: Theme::default(),
                },
            )),
            frame.area(),
        );
    })?;
    let text: String = terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(ratatui::buffer::Cell::symbol)
        .collect();
    assert!(text.contains("Headphones"));
    assert!(text.contains("85%"));
    assert!(text.contains("Mouse"));
    assert!(text.contains("Nearby devices"));
    assert!(text.contains("Keyboard"));
    assert!(!text.contains("101%"));
    Ok(())
}
