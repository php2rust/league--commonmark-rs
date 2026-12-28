//! `UniqueSlugNormalizer`: adds `-1`, `-2` ... to slugs already used.
//!
//! Upstream: league/commonmark src/Normalizer/UniqueSlugNormalizer.php

use std::collections::HashMap;

use php2rs_compatibility_tools::value::PhpArray;

use super::{TextNormalizerInterface, UniqueSlugNormalizerInterface};

/// `UniqueSlugNormalizer`.
#[derive(Debug)]
pub struct UniqueSlugNormalizer {
    inner_normalizer: Box<dyn TextNormalizerInterface>,
    reserved: HashMap<String, i64>,
    already_used: HashMap<String, i64>,
}

impl UniqueSlugNormalizer {
    /// `new UniqueSlugNormalizer($innerNormalizer, $reservedSlugs)`.
    pub fn new(
        inner_normalizer: Box<dyn TextNormalizerInterface>,
        reserved_slugs: impl IntoIterator<Item = String>,
    ) -> Self {
        let reserved: HashMap<String, i64> =
            reserved_slugs.into_iter().map(|slug| (slug, 1)).collect();
        Self {
            inner_normalizer,
            already_used: reserved.clone(),
            reserved,
        }
    }
}

impl TextNormalizerInterface for UniqueSlugNormalizer {
    fn class(&self) -> &'static str {
        "League\\CommonMark\\Normalizer\\UniqueSlugNormalizer"
    }

    fn as_unique_mut(&mut self) -> Option<&mut dyn UniqueSlugNormalizerInterface> {
        Some(self)
    }

    fn normalize(&mut self, text: &str, context: &PhpArray) -> String {
        let mut normalized = self.inner_normalizer.normalize(text, context);

        // If it's not unique, add an incremental number to the end until we
        // get a unique version. Suffixes are handed out in ascending order and
        // are never given back, so we can pick up where the previous collision
        // left off instead of re-checking suffixes we know are taken.
        if let Some(&start) = self.already_used.get(&normalized) {
            let mut suffix = start;
            while self
                .already_used
                .contains_key(&format!("{normalized}-{suffix}"))
            {
                suffix += 1;
            }

            self.already_used.insert(normalized.clone(), suffix + 1);

            normalized = format!("{normalized}-{suffix}");
        }

        self.already_used.insert(normalized.clone(), 1);

        normalized
    }
}

impl UniqueSlugNormalizerInterface for UniqueSlugNormalizer {
    fn clear_history(&mut self) {
        self.already_used.clone_from(&self.reserved);
    }
}
