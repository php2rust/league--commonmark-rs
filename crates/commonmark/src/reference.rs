//! Link reference definitions and the map that holds them.
//!
//! Upstream: league/commonmark src/Reference/Reference.php src/Reference/ReferenceInterface.php src/Reference/ReferenceMap.php src/Reference/ReferenceMapInterface.php src/Reference/ReferenceableInterface.php src/Reference/MemoryLimitedReferenceMap.php

#![expect(
    clippy::disallowed_types,
    reason = "a reference map is one object shared by the document and its parsers"
)]

pub mod reference_parser;

use std::cell::RefCell;
use std::fmt::Debug;
use std::rc::Rc;

use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Value};

pub use self::reference_parser::ReferenceParser;
use crate::normalizer::TextNormalizer;

/// `League\\CommonMark\\Reference\\Reference`.
pub const REFERENCE: &str = "League\\CommonMark\\Reference\\Reference";
/// `League\\CommonMark\\Reference\\ReferenceInterface`.
pub const REFERENCE_INTERFACE: &str = "League\\CommonMark\\Reference\\ReferenceInterface";

/// `Reference` (`ReferenceInterface`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    label: String,
    destination: String,
    title: String,
}

impl Reference {
    /// `new Reference($label, $destination, $title)`.
    pub fn new(label: &str, destination: &str, title: &str) -> Self {
        Self {
            label: label.to_owned(),
            destination: destination.to_owned(),
            title: title.to_owned(),
        }
    }

    /// `getLabel()`.
    pub fn get_label(&self) -> &str {
        &self.label
    }

    /// `getDestination()`.
    pub fn get_destination(&self) -> &str {
        &self.destination
    }

    /// `getTitle()`.
    pub fn get_title(&self) -> &str {
        &self.title
    }
}

impl PhpObject for Reference {
    fn class(&self) -> &str {
        REFERENCE
    }

    fn properties(&self) -> PhpArray {
        let mut properties = PhpArray::new();
        properties.insert("label", Value::from(self.label.as_str()));
        properties.insert("destination", Value::from(self.destination.as_str()));
        properties.insert("title", Value::from(self.title.as_str()));
        properties
    }

    fn instance_of(&self, class: &str) -> bool {
        class == REFERENCE || class == REFERENCE_INTERFACE
    }
}

/// `ReferenceMapInterface`.
pub trait ReferenceMapInterface: Debug {
    /// `add($reference)`.
    fn add(&mut self, reference: Reference);

    /// `contains($label)`.
    fn contains(&self, label: &str) -> bool;

    /// `get($label)`.
    fn get(&mut self, label: &str) -> Option<Reference>;

    /// `getIterator()`: normalized label and reference.
    fn references(&self) -> Vec<(String, Reference)>;

    /// `count()`.
    fn count(&self) -> usize;
}

/// A reference map shared like a PHP object.
pub type SharedReferenceMap = Rc<RefCell<dyn ReferenceMapInterface>>;

/// `new ReferenceMap()`, shared.
pub fn shared_reference_map() -> SharedReferenceMap {
    Rc::new(RefCell::new(ReferenceMap::default()))
}

/// `ReferenceMap`: references by normalized label.
#[derive(Debug, Clone, Default)]
pub struct ReferenceMap {
    references: Vec<(String, Reference)>,
}

impl ReferenceMapInterface for ReferenceMap {
    fn add(&mut self, reference: Reference) {
        // Normalize the key
        let key = TextNormalizer::normalize_text(reference.get_label());
        // Store the reference
        if let Some(slot) = self.references.iter_mut().find(|(k, _)| *k == key) {
            slot.1 = reference;
        } else {
            self.references.push((key, reference));
        }
    }

    fn contains(&self, label: &str) -> bool {
        if self.references.is_empty() {
            return false;
        }

        let label = TextNormalizer::normalize_text(label);

        self.references.iter().any(|(k, _)| *k == label)
    }

    fn get(&mut self, label: &str) -> Option<Reference> {
        if self.references.is_empty() {
            return None;
        }

        let label = TextNormalizer::normalize_text(label);

        self.references
            .iter()
            .find(|(k, _)| *k == label)
            .map(|(_, r)| r.clone())
    }

    fn references(&self) -> Vec<(String, Reference)> {
        self.references.clone()
    }

    fn count(&self) -> usize {
        self.references.len()
    }
}

/// `MemoryLimitedReferenceMap::MINIMUM_SIZE`.
const MINIMUM_SIZE: i64 = 100_000;

/// `MemoryLimitedReferenceMap`: stops resolving references once their
/// destinations and titles add up to the limit.
#[derive(Debug)]
pub struct MemoryLimitedReferenceMap {
    decorated: SharedReferenceMap,
    remaining: i64,
}

impl MemoryLimitedReferenceMap {
    /// `new MemoryLimitedReferenceMap($decorated, $maxSize)`.
    pub fn new(decorated: SharedReferenceMap, max_size: i64) -> Self {
        Self {
            decorated,
            remaining: MINIMUM_SIZE.max(max_size),
        }
    }
}

impl ReferenceMapInterface for MemoryLimitedReferenceMap {
    fn add(&mut self, reference: Reference) {
        self.decorated.borrow_mut().add(reference);
    }

    fn contains(&self, label: &str) -> bool {
        self.decorated.borrow().contains(label)
    }

    fn get(&mut self, label: &str) -> Option<Reference> {
        let reference = self.decorated.borrow_mut().get(label)?;

        // Check for expansion limit
        self.remaining -=
            i64::try_from(reference.get_destination().len() + reference.get_title().len())
                .unwrap_or(i64::MAX);
        if self.remaining < 0 {
            return None;
        }

        Some(reference)
    }

    fn references(&self) -> Vec<(String, Reference)> {
        self.decorated.borrow().references()
    }

    fn count(&self) -> usize {
        self.decorated.borrow().count()
    }
}
