use super::super::state::{Entry, Kind, Picker, Purpose};
use crate::storage::bytes;

const ROWS: usize = 8;
const WIDTH: usize = 46;

// always the same height, so the popup doesn't jump while typing
pub fn rows(picker: &Picker) -> String {
    let selected = picker.cursor.selected().unwrap_or(0);
    let first = selected.saturating_sub(ROWS.saturating_sub(1));
    let mut rows: Vec<_> = picker
        .entries
        .iter()
        .enumerate()
        .skip(first)
        .take(ROWS)
        .map(|(index, entry)| {
            let marker = if index == selected { "›" } else { " " };
            format!("{marker} {}", _row(entry))
        })
        .collect();
    if rows.is_empty() {
        rows.push(_empty(picker).into());
    }
    rows.resize(ROWS, String::new());
    rows.push(picker.error.clone());
    rows.join("\n")
}

fn _row(entry: &Entry) -> String {
    let name: String = entry.name.chars().take(WIDTH).collect();
    match entry.kind {
        Kind::Folder => format!("{name}/"),
        Kind::Image(size) => {
            format!("{name:<WIDTH$}  {}", bytes(size))
        }
    }
}

const fn _empty(picker: &Picker) -> &'static str {
    match picker.purpose {
        Purpose::Open => "  No images here",
        Purpose::Save => "  No folders here",
    }
}
