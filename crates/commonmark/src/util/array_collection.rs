//! `ArrayCollection`: an array wrapped in an object.
//!
//! Upstream: league/commonmark src/Util/ArrayCollection.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// `ArrayCollection`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ArrayCollection {
    elements: PhpArray,
}

impl ArrayCollection {
    /// `new ArrayCollection($elements)`.
    pub const fn new(elements: PhpArray) -> Self {
        Self { elements }
    }

    /// `first()`: the first value, `false` when empty (`reset()`).
    pub fn first(&self) -> Value {
        self.elements
            .first()
            .map_or(Value::Bool(false), |(_, v)| v.clone())
    }

    /// `last()`: the last value, `false` when empty (`end()`).
    pub fn last(&self) -> Value {
        self.elements
            .last()
            .map_or(Value::Bool(false), |(_, v)| v.clone())
    }

    /// `getIterator()`.
    pub fn iter(&self) -> impl Iterator<Item = (&Key, &Value)> {
        self.elements.iter()
    }

    /// `count()`.
    pub fn count(&self) -> usize {
        self.elements.len()
    }

    /// `offsetExists($offset)` (`array_key_exists()`).
    pub fn offset_exists(&self, offset: &Key) -> bool {
        self.elements.contains_key(offset)
    }

    /// `offsetGet($offset)`: `null` when missing.
    pub fn offset_get(&self, offset: &Key) -> Value {
        self.elements.get(offset).cloned().unwrap_or(Value::Null)
    }

    /// `offsetSet($offset, $value)`: `$collection[] = $value` with `None`.
    pub fn offset_set(&mut self, offset: Option<Key>, value: Value) {
        match offset {
            None => {
                // `[]` after PHP_INT_MAX warns and adds nothing.
                let _ = self.elements.push(value);
            }
            Some(offset) => self.elements.insert(offset, value),
        }
    }

    /// `offsetUnset($offset)`.
    pub fn offset_unset(&mut self, offset: &Key) {
        self.elements.remove(offset);
    }

    /// `slice($offset, $length)`: `array_slice(.., true)`, keys kept.
    pub fn slice(&self, offset: i64, length: Option<i64>) -> PhpArray {
        let count = i64::try_from(self.elements.len()).unwrap_or(i64::MAX);
        let start = if offset < 0 {
            (count + offset).max(0)
        } else {
            offset.min(count)
        };
        let end = match length {
            None => count,
            Some(l) if l < 0 => (count + l).max(start),
            Some(l) => start.saturating_add(l).min(count),
        };
        let mut slice = PhpArray::new();
        for (key, value) in self
            .elements
            .iter()
            .skip(usize::try_from(start).unwrap_or(0))
            .take(usize::try_from(end - start).unwrap_or(0))
        {
            slice.insert(key.clone(), value.clone());
        }
        slice
    }

    /// `toArray()`.
    pub fn to_array(&self) -> PhpArray {
        self.elements.clone()
    }
}
