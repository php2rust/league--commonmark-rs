//! `SlugNormalizer`: text to a URL slug.
//!
//! Upstream: league/commonmark src/Normalizer/SlugNormalizer.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value, ops};

use super::TextNormalizerInterface;
use crate::config::ReadOnlyConfiguration;
use crate::exception::Result;
use crate::util::mb;

/// `SlugNormalizer`.
#[derive(Debug, Clone, Copy)]
pub struct SlugNormalizer {
    default_max_length: i64,
}

impl Default for SlugNormalizer {
    fn default() -> Self {
        Self {
            default_max_length: 255,
        }
    }
}

impl SlugNormalizer {
    /// `setConfiguration($configuration)`: the
    /// `slug_normalizer/max_length` option.
    pub const fn set_max_length(&mut self, max_length: i64) {
        self.default_max_length = max_length;
    }
}

/// `preg_replace('/[^\p{L}\p{Nd}\p{Nl}\p{M}-]+/u', '', $slug)`.
fn is_slug_char(c: char) -> bool {
    c == '-' || mb::is_letter_digit_or_mark(c)
}

impl TextNormalizerInterface for SlugNormalizer {
    fn class(&self) -> &'static str {
        "League\\CommonMark\\Normalizer\\SlugNormalizer"
    }

    fn set_configuration(&mut self, configuration: &ReadOnlyConfiguration) -> Result<()> {
        self.default_max_length = ops::to_int(&configuration.get("slug_normalizer/max_length")?);
        Ok(())
    }

    fn normalize(&mut self, text: &str, context: &PhpArray) -> String {
        // Add any requested prefix
        let prefix = context
            .get(&Key::from("prefix"))
            .and_then(Value::to_php_string_or_stringable)
            .map_or_else(String::new, |v| String::from_utf8_lossy(&v).into_owned());
        let slug = format!("{prefix}{text}");
        // Trim whitespace
        let slug = mb::trim(&slug);
        // Convert to lowercase
        let slug = mb::strtolower(slug);
        // Try replacing whitespace with a dash
        let mut dashed = String::with_capacity(slug.len());
        let mut in_space = false;
        for c in slug.chars() {
            if mb::is_pcre_space(c) {
                if !in_space {
                    dashed.push('-');
                }
                in_space = true;
            } else {
                dashed.push(c);
                in_space = false;
            }
        }
        // Try removing characters other than letters, numbers, and marks.
        let mut slug: String = dashed.chars().filter(|&c| is_slug_char(c)).collect();
        // Trim to requested length if given
        let length = match context.get(&Key::from("length")) {
            Some(Value::Null) | None => self.default_max_length,
            Some(v) => ops::to_int(v),
        };
        if length != 0 {
            slug = mb::substr(&slug, 0, Some(length));
        }

        slug
    }
}
