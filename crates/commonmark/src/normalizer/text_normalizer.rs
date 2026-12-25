//! `TextNormalizer`: reference labels compare case-folded with collapsed
//! whitespace.
//!
//! Upstream: league/commonmark src/Normalizer/TextNormalizer.php

use php2rs_compatibility_tools::value::PhpArray;

use super::TextNormalizerInterface;
use crate::util::mb;

/// `TextNormalizer`.
#[derive(Debug, Clone, Copy, Default)]
pub struct TextNormalizer;

impl TextNormalizer {
    /// `normalize($text)` (the context is unused).
    pub fn normalize_text(text: &str) -> String {
        // Collapse internal whitespace to single space and remove
        // leading/trailing whitespace
        let mut collapsed = String::with_capacity(text.len());
        let mut in_space = false;
        for c in mb::trim(text).chars() {
            if matches!(c, ' ' | '\t' | '\r' | '\n') {
                if !in_space {
                    collapsed.push(' ');
                }
                in_space = true;
            } else {
                collapsed.push(c);
                in_space = false;
            }
        }

        // Is it strictly ASCII? If so, we can use strtolower() instead (faster)
        if collapsed.is_ascii() {
            return collapsed.to_ascii_lowercase();
        }

        mb::case_fold(&collapsed)
    }
}

impl TextNormalizerInterface for TextNormalizer {
    fn class(&self) -> &'static str {
        "League\\CommonMark\\Normalizer\\TextNormalizer"
    }

    fn normalize(&mut self, text: &str, _context: &PhpArray) -> String {
        Self::normalize_text(text)
    }
}
