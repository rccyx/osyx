mod order;

use crate::library::Flavor;
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet},
};
use toml::{Table, Value};

pub const SWATCHES: usize = 8;

pub struct Catalog {
    pub palettes: Vec<Palette>,
    pub active: Option<usize>,
}

pub struct Palette {
    pub name: String,
    pub colors: Vec<u32>,
}

struct Colors<'a> {
    table: &'a mut BTreeSet<u32>,
    counts: &'a mut BTreeMap<u32, usize>,
}

impl Catalog {
    pub fn new(
        flavors: &BTreeMap<String, Flavor>,
        active: Option<&str>,
    ) -> Self {
        let palettes = flavors
            .values()
            .map(|flavor| Palette {
                name: flavor.name.clone(),
                colors: _rank(&flavor.colors),
            })
            .collect();
        let palettes = order::group(palettes);
        let active = palettes.iter().position(|palette| {
            Some(palette.name.as_str()) == active
        });
        Self { palettes, active }
    }
}

fn _rank(preset: &Table) -> Vec<u32> {
    let mut counts = BTreeMap::new();

    _count(preset, &mut counts);

    let mut ranked: Vec<_> = counts.into_iter().collect();

    ranked
        .sort_unstable_by_key(|&(rgb, count)| (Reverse(count), rgb));

    ranked.into_iter().map(|(rgb, _)| rgb).collect()
}

fn _count(table: &Table, counts: &mut BTreeMap<u32, usize>) {
    let mut colors = BTreeSet::new();

    for value in table.values() {
        _visit(
            value,
            Colors {
                table: &mut colors,
                counts,
            },
        );
    }

    for rgb in colors {
        let count = counts.entry(rgb).or_default();
        *count = count.saturating_add(1);
    }
}

fn _visit(value: &Value, colors: Colors<'_>) {
    let Colors { table, counts } = colors;

    match value {
        Value::Table(nested) => _count(nested, counts),
        Value::Array(values) => values.iter().for_each(|value| {
            _visit(
                value,
                Colors {
                    table: &mut *table,
                    counts: &mut *counts,
                },
            );
        }),
        Value::String(hex) => table.extend(rgb(hex)),
        _ => (),
    }
}

pub fn rgb(hex: &str) -> Option<u32> {
    let hex = hex.strip_prefix('#').unwrap_or(hex);

    let valid =
        hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit());

    valid.then(|| u32::from_str_radix(hex, 16).ok()).flatten()
}
