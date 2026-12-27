use super::Tab;
use crate::model::{Device, Snapshot};
use std::collections::HashSet;

#[derive(Clone, Copy)]
pub(super) struct Rows<'a> {
    pub adapter: Option<&'a str>,
    pub tab: Tab,
    pub nearby: &'a HashSet<String>,
}

pub(super) fn _rows<'a>(
    snapshot: &'a Snapshot,
    filter: Rows<'_>,
) -> Vec<&'a Device> {
    let mut rows: Vec<_> = snapshot
        .devices
        .iter()
        .filter(|d| Some(d.target.adapter.as_str()) == filter.adapter)
        .filter(|d| match filter.tab {
            Tab::Devices => {
                d.connected
                    || !d.saved()
                        && (d.rssi.is_some()
                            || filter.nearby.contains(&d.target.path))
            }
            Tab::Saved => d.saved(),
        })
        .collect();
    rows.sort_by_key(|d| !d.connected);
    rows
}

#[derive(Clone, Copy)]
pub(super) struct Selection<'a> {
    pub previous: Option<&'a str>,
    pub index: Option<usize>,
}

pub(super) fn _selection(
    rows: &[&Device],
    selection: Selection<'_>,
) -> Option<usize> {
    let Selection { previous, index } = selection;
    if rows.is_empty() {
        return None;
    }
    previous
        .and_then(|path| {
            rows.iter().position(|d| d.target.path == path)
        })
        .or_else(|| {
            Some(
                index
                    .unwrap_or_default()
                    .min(rows.len().saturating_sub(1)),
            )
        })
}
