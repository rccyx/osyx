use ratatui::widgets::ListState;

pub struct Movement {
    pub count: usize,
    pub forward: bool,
    pub wrap: bool,
}

#[derive(Clone)]
pub struct Marks<T>(Vec<T>);

pub fn navigate(cursor: &mut ListState, movement: Movement) {
    cursor.select(movement.index(cursor.selected().unwrap_or(0)));
}

impl Movement {
    #[must_use]
    pub const fn index(self, current: usize) -> Option<usize> {
        let Some(last) = self.count.checked_sub(1) else {
            return None;
        };
        let current = if current > last { last } else { current };
        Some(match (self.forward, self.wrap) {
            (true, true) if current == last => 0,
            (true, _) if current == last => last,
            (true, _) => current.saturating_add(1),
            (false, true) if current == 0 => last,
            (false, _) => current.saturating_sub(1),
        })
    }
}

impl<T> Default for Marks<T> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<T: Eq> Marks<T> {
    pub fn toggle(&mut self, key: T) {
        if let Some(index) =
            self.0.iter().position(|marked| *marked == key)
        {
            self.0.remove(index);
        } else {
            self.0.push(key);
        }
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    #[must_use]
    pub fn entries(&self) -> &[T] {
        &self.0
    }

    #[must_use]
    pub fn picks(&self, selected: Option<&T>) -> Vec<T>
    where
        T: Clone,
    {
        if self.0.is_empty() {
            return selected.cloned().into_iter().collect();
        }
        self.0.clone()
    }
}
