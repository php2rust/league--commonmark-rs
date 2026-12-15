//! Text normalizers: reference labels, slugs, unique slugs.
//!
//! Upstream: league/commonmark src/Normalizer/TextNormalizerInterface.php src/Normalizer/UniqueSlugNormalizerInterface.php

pub mod slug_normalizer;
pub mod text_normalizer;
pub mod unique_slug_normalizer;

use std::fmt;

use php_value::PhpArray;

pub use self::slug_normalizer::SlugNormalizer;
pub use self::text_normalizer::TextNormalizer;
pub use self::unique_slug_normalizer::UniqueSlugNormalizer;

/// `TextNormalizerInterface`.
pub trait TextNormalizerInterface: fmt::Debug {
    /// `normalize($text, $context)`.
    fn normalize(&mut self, text: &str, context: &PhpArray) -> String;
}

/// `UniqueSlugNormalizerInterface`.
pub trait UniqueSlugNormalizerInterface: TextNormalizerInterface {
    /// `clearHistory()`.
    fn clear_history(&mut self);
}

/// `UniqueSlugNormalizerInterface::DISABLED`.
pub const DISABLED: bool = false;
/// `UniqueSlugNormalizerInterface::PER_ENVIRONMENT`.
pub const PER_ENVIRONMENT: &str = "environment";
/// `UniqueSlugNormalizerInterface::PER_DOCUMENT`.
pub const PER_DOCUMENT: &str = "document";
