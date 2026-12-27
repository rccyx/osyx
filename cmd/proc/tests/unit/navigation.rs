use proc::{Identity, Snapshot};
use ratatui::{
    Terminal, backend::TestBackend, crossterm::event::KeyCode,
};

use super::{App, Outcome, key, selected, snapshot, view};

fn many() -> Outcome<Snapshot> {
    let mut snapshot = snapshot()?;
    let prototype =
        snapshot.processes.first().ok_or("missing process")?.clone();
    snapshot.processes = (100..300)
        .map(|pid| {
            let mut process = prototype.clone();
            process.id = Identity {
                pid,
                start_ticks: u64::from(pid),
            };
            process.name = format!("worker-{pid}");
            process.cpu =
                Some(u64::from(300_u32.saturating_sub(pid)));
            process.rss = Some(u64::from(pid));
            process
        })
        .collect();
    Ok(snapshot)
}

#[test]
fn jumps_by_decimal_prefix_and_consumes_it_on_one_movement() -> Outcome
{
    let mut app = App::new(many()?);
    assert_eq!(selected(&app)?.id.pid, 100);
    for digit in ['5', '5'] {
        key(&mut app, KeyCode::Char(digit));
    }
    assert_eq!(app.jump, Some(55));
    assert_eq!(selected(&app)?.id.pid, 100);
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
    let display = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(ratatui::buffer::Cell::symbol)
        .collect::<String>();
    assert!(display.contains("jump 55"));
    key(&mut app, KeyCode::Down);
    assert_eq!(selected(&app)?.id.pid, 155);
    assert_eq!(app.jump, None);
    key(&mut app, KeyCode::Down);
    assert_eq!(selected(&app)?.id.pid, 156);
    for digit in ['2', '6'] {
        key(&mut app, KeyCode::Char(digit));
    }
    key(&mut app, KeyCode::Up);
    assert_eq!(selected(&app)?.id.pid, 130);
    Ok(())
}

#[test]
fn clamps_large_jumps_and_cancels_pending_count() -> Outcome {
    let mut app = App::new(many()?);
    for _ in 0..30 {
        key(&mut app, KeyCode::Char('9'));
    }
    key(&mut app, KeyCode::Down);
    assert_eq!(selected(&app)?.id.pid, 299);
    for _ in 0..30 {
        key(&mut app, KeyCode::Char('9'));
    }
    key(&mut app, KeyCode::Up);
    assert_eq!(selected(&app)?.id.pid, 100);
    key(&mut app, KeyCode::Char('5'));
    key(&mut app, KeyCode::Esc);
    key(&mut app, KeyCode::Down);
    assert_eq!(selected(&app)?.id.pid, 101);
    key(&mut app, KeyCode::Char('5'));
    key(&mut app, KeyCode::Char('/'));
    for digit in ['1', '5', '0'] {
        key(&mut app, KeyCode::Char(digit));
    }
    assert_eq!(app.query, "150");
    assert_eq!(app.jump, None);
    assert_eq!(selected(&app)?.id.pid, 150);
    Ok(())
}

#[test]
fn cpu_and_memory_always_start_at_the_highest_rank() -> Outcome {
    let mut app = App::new(many()?);
    key(&mut app, KeyCode::End);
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
    assert!(app.cursor.offset() > 0);
    key(&mut app, KeyCode::Char('m'));
    assert_eq!(app.cursor.offset(), 0);
    assert_eq!(selected(&app)?.id.pid, 299);
    let pids = |app: &App| {
        app.rows
            .iter()
            .filter_map(|row| {
                app.snapshot
                    .processes
                    .get(row.index)
                    .map(|process| process.id.pid)
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(pids(&app), (100..300).rev().collect::<Vec<_>>());
    key(&mut app, KeyCode::End);
    key(&mut app, KeyCode::Char('m'));
    assert_eq!(selected(&app)?.id.pid, 299);
    key(&mut app, KeyCode::Char('t'));
    assert!(app.tree);
    key(&mut app, KeyCode::Char('c'));
    assert!(!app.tree);
    assert_eq!(app.cursor.offset(), 0);
    assert_eq!(selected(&app)?.id.pid, 100);
    assert_eq!(pids(&app), (100..300).collect::<Vec<_>>());
    Ok(())
}

#[test]
fn keeps_rank_stable_when_live_cpu_usage_changes_dramatically()
-> Outcome {
    let mut app = App::new(many()?);
    key(&mut app, KeyCode::Char(' '));
    let marked = selected(&app)?.id;
    let mut next = many()?;
    let process = next
        .processes
        .iter_mut()
        .find(|process| process.id == marked)
        .ok_or("missing old leader")?;
    process.cpu = Some(0);
    app.update(next);
    assert_eq!(app.cursor.selected(), Some(0));
    assert_eq!(selected(&app)?.id.pid, 101);
    assert_eq!(selected(&app)?.cpu, Some(199));
    assert!(app.marks.contains(&marked));
    for digit in ['5', '5'] {
        key(&mut app, KeyCode::Char(digit));
    }
    app.update(many()?);
    assert_eq!(app.jump, Some(55));
    key(&mut app, KeyCode::Down);
    assert_eq!(app.cursor.selected(), Some(55));
    assert_eq!(selected(&app)?.id.pid, 155);
    Ok(())
}
