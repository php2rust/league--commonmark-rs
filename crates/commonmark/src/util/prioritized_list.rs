//! `PrioritizedList`: items in descending priority, equal priorities in
//! insertion order.
//!
//! Upstream: league/commonmark src/Util/PrioritizedList.php

use std::collections::BTreeMap;

/// `PrioritizedList`.
#[derive(Debug, Clone)]
pub struct PrioritizedList<T> {
    list: BTreeMap<i64, Vec<T>>,
}

impl<T> Default for PrioritizedList<T> {
    fn default() -> Self {
        Self {
            list: BTreeMap::new(),
        }
    }
}

impl<T> PrioritizedList<T> {
    /// `add($item, $priority)`.
    pub fn add(&mut self, item: T, priority: i64) {
        self.list.entry(priority).or_default().push(item);
    }

    /// `getIterator()`: highest priority first.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.list.values().rev().flatten()
    }
}
