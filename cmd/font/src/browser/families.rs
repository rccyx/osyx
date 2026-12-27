use crate::catalog::Face;
use ratatui::widgets::ListState;
use std::{collections::BTreeMap, path::PathBuf};

#[derive(Default)]
pub(super) struct Families {
    _groups: Vec<Family>,
    _open: Option<usize>,
    _rows: Vec<usize>,
    pub cursor: ListState,
}

struct Family {
    _name: String,
    _faces: Vec<Face>,
}

pub struct FamilyRows<'a> {
    pub faces: Vec<Face>,
    pub installed: &'a [PathBuf],
    pub query: &'a str,
}

impl Families {
    pub(super) fn replace(&mut self, family_rows: FamilyRows<'_>) {
        let FamilyRows {
            faces,
            installed,
            query,
        } = family_rows;
        let previous =
            self._current().map(|family| family._name.clone());
        let selected = self
            ._open
            .and_then(|_| self.selected(query))
            .map(|face| (face.file.clone(), face.index));
        let mut groups = BTreeMap::new();
        for face in faces {
            let name = _group(&face.family);
            let family = groups
                .entry(name.to_lowercase())
                .or_insert_with(|| Family {
                    _name: name.to_owned(),
                    _faces: Vec::new(),
                });
            family._faces.push(face);
        }
        self._groups = groups.into_values().collect();
        if let Some((group, face)) = self._imported(installed) {
            self._open = Some(group);
            self.filter(query);
            self.cursor.select(Some(face));
            return;
        }
        let group = previous.and_then(|name| {
            self._groups
                .iter()
                .position(|family| family._name == name)
        });
        self._open = self._open.and(group);
        self.filter(query);
        if let Some(row) = self._find(selected) {
            self.cursor.select(Some(row));
        } else if self._open.is_none() {
            self._select_group(group);
        }
    }

    pub(super) fn filter(&mut self, query: &str) {
        let query = query.to_lowercase();
        let terms: Vec<_> = query.split_whitespace().collect();
        self._rows = match self
            ._open
            .and_then(|index| self._groups.get(index))
        {
            Some(group) => group
                ._faces
                .iter()
                .enumerate()
                .filter(|(_, face)| _matches(face, &terms))
                .map(|(index, _)| index)
                .collect(),
            None => self
                ._groups
                .iter()
                .enumerate()
                .filter(|(_, group)| {
                    group
                        ._faces
                        .iter()
                        .any(|face| _matches(face, &terms))
                })
                .map(|(index, _)| index)
                .collect(),
        };
        self.cursor = ListState::default()
            .with_selected((!self._rows.is_empty()).then_some(0));
    }

    pub(super) fn enter(&mut self, query: &str) {
        let selected = self
            .selected(query)
            .map(|face| (face.file.clone(), face.index));
        self._open = self._row();
        self.filter(query);
        if let Some(row) = self._find(selected) {
            self.cursor.select(Some(row));
        }
    }

    pub(super) fn back(&mut self, query: &str) {
        let group = self._open.take();
        self.filter(query);
        self._select_group(group);
    }

    pub(super) fn title(&self) -> Option<&str> {
        self._open
            .and_then(|index| self._groups.get(index))
            .map(|family| family._name.as_str())
    }

    pub(super) const fn len(&self) -> usize {
        self._rows.len()
    }

    pub(super) fn selected(&self, query: &str) -> Option<&Face> {
        let family = self._current()?;
        if self._open.is_some() {
            return family._faces.get(self._row()?);
        }
        let query = query.to_lowercase();
        let terms: Vec<_> = query.split_whitespace().collect();
        let mut faces = family
            ._faces
            .iter()
            .filter(|face| _matches(face, &terms));
        let first = faces.next()?;
        if _default_face(first) {
            return Some(first);
        }
        faces.find(|face| _default_face(face)).or(Some(first))
    }

    pub(super) fn labels(&self) -> Vec<String> {
        if self._open.is_some() {
            return self._faces().map(Face::label).collect();
        }
        self._rows
            .iter()
            .filter_map(|index| self._groups.get(*index))
            .map(|family| {
                format!("{}  ({})", family._name, family._faces.len())
            })
            .collect()
    }

    fn _row(&self) -> Option<usize> {
        self.cursor
            .selected()
            .and_then(|index| self._rows.get(index))
            .copied()
    }

    fn _current(&self) -> Option<&Family> {
        self._groups.get(self._open.or_else(|| self._row())?)
    }

    fn _faces(&self) -> impl Iterator<Item = &Face> {
        self._open
            .and_then(|index| self._groups.get(index))
            .into_iter()
            .flat_map(|family| {
                self._rows
                    .iter()
                    .filter_map(|index| family._faces.get(*index))
            })
    }

    // the row of a face picked before the list changed, if it's still shown
    fn _find(&self, face: Option<(PathBuf, u32)>) -> Option<usize> {
        let (file, index) = face?;
        self._faces()
            .position(|face| face.file == file && face.index == index)
    }

    fn _imported(&self, files: &[PathBuf]) -> Option<(usize, usize)> {
        self._groups.iter().enumerate().find_map(|(group, family)| {
            let face = family
                ._faces
                .iter()
                .position(|face| files.contains(&face.file))?;
            Some((group, face))
        })
    }

    fn _select_group(&mut self, group: Option<usize>) {
        if let Some(row) = group.and_then(|group| {
            self._rows.iter().position(|index| *index == group)
        }) {
            self.cursor.select(Some(row));
        }
    }
}

fn _group(family: &str) -> &str {
    if let Some((name, _)) = family.split_once(' ')
        && name.eq_ignore_ascii_case("Iosevka")
    {
        return name;
    }
    if let Some((base, suffix)) = family.rsplit_once(' ')
        && suffix
            .strip_suffix("pt")
            .is_some_and(|size| size.parse::<u16>().is_ok())
    {
        return base;
    }
    family
}

fn _matches(face: &Face, terms: &[&str]) -> bool {
    if terms.is_empty() {
        return true;
    }
    let label = face.label().to_lowercase();
    terms.iter().all(|term| label.contains(term))
}

fn _default_face(face: &Face) -> bool {
    ["Regular", "Book", "Roman"]
        .iter()
        .any(|style| face.style.eq_ignore_ascii_case(style))
}
