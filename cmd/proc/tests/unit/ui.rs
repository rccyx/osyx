use proc::{Action, Identity, Monitor, Process, Snapshot};
use ratatui::{
    Terminal,
    backend::TestBackend,
    crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers},
};
use std::error::Error;

use super::{App, rows::Order, view};

type Outcome<T = ()> = Result<T, Box<dyn Error>>;

fn snapshot() -> Outcome<Snapshot> {
    let process = Monitor::new()
        .sample()?
        .processes
        .into_iter()
        .find(|process| process.id.pid == std::process::id())
        .ok_or("test process not visible")?;
    let make = |pid, name: &str, cpu, rss, parent| {
        let mut process = process.clone();
        process.id = Identity {
            pid,
            start_ticks: u64::from(pid),
        };
        process.name = name.into();
        process.cpu = Some(cpu);
        process.rss = Some(rss);
        process.parent = parent;
        process
    };
    Ok(Snapshot {
        processes: vec![
            make(20, "firefox", 2000, 100, 10),
            make(10, "cargo", 1000, 200, 1),
            make(30, "rustc", 3000, 300, 10),
        ],
        cpu: Some(6000),
        memory_total: 1024,
        memory_available: 512,
        inaccessible: 0,
    })
}

fn key(app: &mut App, code: KeyCode) {
    assert!(
        app.event(Event::Key(KeyEvent::new(
            code,
            KeyModifiers::NONE
        )))
    );
}

fn selected(app: &App) -> Outcome<&Process> {
    Ok(app.selected().ok_or("no selected process")?)
}

#[test]
fn resets_to_top_on_sort_and_preserves_marks_across_refresh()
-> Outcome {
    let mut app = App::new(snapshot()?);
    assert_eq!(selected(&app)?.name, "rustc");
    key(&mut app, KeyCode::Char(' '));
    key(&mut app, KeyCode::Down);
    assert_eq!(selected(&app)?.name, "firefox");
    key(&mut app, KeyCode::Char(' '));
    key(&mut app, KeyCode::Char('m'));
    assert_eq!(app.order, Order::Memory);
    assert_eq!(selected(&app)?.name, "rustc");
    let mut next = snapshot()?;
    next.processes.reverse();
    app.update(next);
    assert_eq!(selected(&app)?.name, "rustc");
    assert_eq!(app.marks.len(), 2);
    key(&mut app, KeyCode::Char('k'));
    let pending =
        app.pending.as_ref().ok_or("missing confirmation")?;
    assert_eq!(pending.action, Action::Terminate);
    assert_eq!(
        pending.ids.iter().map(|id| id.pid).collect::<Vec<_>>(),
        vec![20, 30]
    );
    key(&mut app, KeyCode::Esc);
    assert!(app.pending.is_none());
    assert_eq!(app.marks.len(), 2);
    Ok(())
}

#[test]
fn never_transfers_marks_to_reused_pids() -> Outcome {
    let mut app = App::new(snapshot()?);
    let old = selected(&app)?.id;
    key(&mut app, KeyCode::Char(' '));
    let mut next = snapshot()?;
    let replaced = next
        .processes
        .iter_mut()
        .find(|process| process.id == old)
        .ok_or("missing original")?;
    replaced.id.start_ticks = old.start_ticks.saturating_add(100);
    app.update(next);
    assert!(app.marks.is_empty());
    assert!(app.snapshot.find(old).is_none());
    Ok(())
}

#[test]
fn keeps_search_and_tree_navigation_consistent() -> Outcome {
    let mut app = App::new(snapshot()?);
    key(&mut app, KeyCode::Char('t'));
    let names: Vec<_> = app
        .rows
        .iter()
        .filter_map(|row| {
            app.snapshot
                .processes
                .get(row.index)
                .map(|process| (process.name.as_str(), row.depth))
        })
        .collect();
    assert_eq!(
        names,
        vec![("cargo", 0), ("rustc", 1), ("firefox", 1)]
    );
    key(&mut app, KeyCode::Char('/'));
    for ch in "frx".chars() {
        key(&mut app, KeyCode::Char(ch));
    }
    assert_eq!(app.rows.len(), 1);
    assert_eq!(selected(&app)?.name, "firefox");
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.inspected, Some(selected(&app)?.id));
    key(&mut app, KeyCode::Esc);
    assert!(app.inspected.is_none());
    key(&mut app, KeyCode::Esc);
    assert_eq!(app.rows.len(), 3);
    assert!(app.tree);
    Ok(())
}

#[test]
fn detail_actions_target_only_the_inspected_process() -> Outcome {
    let mut app = App::new(snapshot()?);
    key(&mut app, KeyCode::Char(' '));
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Char('p'));
    let pending =
        app.pending.as_ref().ok_or("missing confirmation")?;
    assert_eq!(pending.ids, vec![selected(&app)?.id]);
    assert_eq!(app.marks.len(), 1);
    Ok(())
}

#[test]
fn renders_resource_totals_and_a_small_process_detail_screen()
-> Outcome {
    let mut app = App::new(snapshot()?);
    let mut terminal = Terminal::new(TestBackend::new(100, 24))?;
    terminal.draw(|frame| {
        view::draw(
            frame,
            tui::Scene {
                state: &mut app,
                theme: tui::Theme::default(),
            },
        );
    })?;
    let output = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(ratatui::buffer::Cell::symbol)
        .collect::<String>();
    assert!(output.contains("3 processes"));
    assert!(output.contains("60.00% used"));
    assert!(output.contains("512 B available"));
    assert!(output.contains("rustc"));
    key(&mut app, KeyCode::Enter);
    terminal.draw(|frame| {
        view::draw(
            frame,
            tui::Scene {
                state: &mut app,
                theme: tui::Theme::default(),
            },
        );
    })?;
    let output = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(ratatui::buffer::Cell::symbol)
        .collect::<String>();
    assert!(output.contains("Resident RAM"));
    assert!(output.contains("Threads"));
    Ok(())
}

#[test]
fn keeps_the_selected_process_visible_when_scrolling_past_the_viewport()
-> Outcome {
    let mut snapshot = snapshot()?;
    let prototype =
        snapshot.processes.first().ok_or("missing process")?.clone();
    snapshot.processes = (100..160)
        .map(|pid| {
            let mut process = prototype.clone();
            process.id = Identity {
                pid,
                start_ticks: u64::from(pid),
            };
            process.name = format!("worker-{pid}");
            process
        })
        .collect();
    let mut app = App::new(snapshot);
    let mut terminal = Terminal::new(TestBackend::new(80, 15))?;
    key(&mut app, KeyCode::End);
    terminal.draw(|frame| {
        view::draw(
            frame,
            tui::Scene {
                state: &mut app,
                theme: tui::Theme::default(),
            },
        );
    })?;
    let output = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(ratatui::buffer::Cell::symbol)
        .collect::<String>();
    assert!(output.contains("worker-159"));
    assert!(!output.contains("worker-100"));
    assert_eq!(selected(&app)?.id.pid, 159);
    key(&mut app, KeyCode::Home);
    terminal.draw(|frame| {
        view::draw(
            frame,
            tui::Scene {
                state: &mut app,
                theme: tui::Theme::default(),
            },
        );
    })?;
    let output = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(ratatui::buffer::Cell::symbol)
        .collect::<String>();
    assert!(output.contains("worker-100"));
    assert_eq!(selected(&app)?.id.pid, 100);
    Ok(())
}

#[path = "navigation.rs"]
mod navigation;
