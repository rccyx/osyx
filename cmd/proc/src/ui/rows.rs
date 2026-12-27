use super::App;
use proc::{Identity, Process};
use std::{
    cmp::Reverse,
    collections::{HashMap, HashSet},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Order {
    Cpu,
    Memory,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Row {
    pub index: usize,
    pub depth: usize,
}

#[derive(Clone, Copy)]
struct Entry<'a> {
    index: usize,
    process: &'a Process,
}

#[derive(Clone, Copy)]
struct Visit<'a> {
    entry: Entry<'a>,
    depth: usize,
}

struct Forest<'a> {
    children: HashMap<u32, Vec<Entry<'a>>>,
    seen: HashSet<Identity>,
    rows: Vec<Row>,
}

pub(super) fn build(app: &App) -> Vec<Row> {
    let query = app.query.to_lowercase();
    let mut entries: Vec<_> = app
        .snapshot
        .processes
        .iter()
        .enumerate()
        .map(|(index, process)| Entry { index, process })
        .filter(|entry| {
            !app.own || entry.process.uid == Some(app.uid)
        })
        .filter(|entry| _matches(entry.process, &query))
        .collect();
    entries.sort_unstable_by_key(|entry| {
        let process = entry.process;
        let (first, second) = match app.order {
            Order::Cpu => (process.cpu, process.rss),
            Order::Memory => (process.rss, process.cpu),
        };
        (Reverse(first), Reverse(second), process.id.pid)
    });
    if app.tree && query.is_empty() {
        return _tree(&entries);
    }
    entries
        .into_iter()
        .map(|entry| Row {
            index: entry.index,
            depth: 0,
        })
        .collect()
}

// a query matches a PID substring, or the name as a subsequence
fn _matches(process: &Process, query: &str) -> bool {
    if query.is_empty() || process.id.pid.to_string().contains(query)
    {
        return true;
    }
    let name = process.name.to_lowercase();
    let mut chars = name.chars();
    query
        .chars()
        .all(|ch| chars.any(|candidate| candidate == ch))
}

fn _tree(entries: &[Entry<'_>]) -> Vec<Row> {
    let starts: HashMap<_, _> = entries
        .iter()
        .map(|entry| {
            (entry.process.id.pid, entry.process.id.start_ticks)
        })
        .collect();
    // a parent that started after its child is a reused PID, so the
    // child is a root
    let (nested, roots): (Vec<_>, Vec<_>) =
        entries.iter().copied().partition(|entry| {
            let process = entry.process;
            process.parent != process.id.pid
                && starts.get(&process.parent).is_some_and(|start| {
                    *start <= process.id.start_ticks
                })
        });
    let mut forest = Forest {
        children: HashMap::new(),
        seen: HashSet::new(),
        rows: Vec::with_capacity(entries.len()),
    };
    for entry in nested {
        let parent = entry.process.parent;
        forest.children.entry(parent).or_default().push(entry);
    }
    // the second pass picks up processes stranded inside a cycle
    for entry in roots.into_iter().chain(entries.iter().copied()) {
        _walk(&mut forest, entry);
    }
    forest.rows
}

fn _walk<'a>(forest: &mut Forest<'a>, root: Entry<'a>) {
    let mut stack = vec![Visit {
        entry: root,
        depth: 0,
    }];
    while let Some(Visit { entry, depth }) = stack.pop() {
        if !forest.seen.insert(entry.process.id) {
            continue;
        }
        forest.rows.push(Row {
            index: entry.index,
            depth,
        });
        let children = forest.children.get(&entry.process.id.pid);
        stack.extend(children.into_iter().flatten().rev().map(
            |child| Visit {
                entry: *child,
                depth: depth.saturating_add(1),
            },
        ));
    }
}
