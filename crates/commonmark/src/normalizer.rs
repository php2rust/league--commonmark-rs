//! Text normalizers: reference labels, slugs, unique slugs.
//!
//! Upstream: league/commonmark src/Normalizer/TextNormalizerInterface.php src/Normalizer/UniqueSlugNormalizerInterface.php

pub mod slug_normalizer;
pub mod text_normalizer;
pub mod unique_slug_normalizer;

use std::fmt;
use std::sync::Mutex;

use php2rs_compatibility_tools::value::{PhpArray, PhpObject};

pub use self::slug_normalizer::SlugNormalizer;
pub use self::text_normalizer::TextNormalizer;
pub use self::unique_slug_normalizer::UniqueSlugNormalizer;
use crate::config::ReadOnlyConfiguration;
use crate::exception::Result;

/// `League\CommonMark\Normalizer\TextNormalizerInterface`.
pub const TEXT_NORMALIZER_INTERFACE: &str =
    "League\\CommonMark\\Normalizer\\TextNormalizerInterface";
/// `League\CommonMark\Normalizer\UniqueSlugNormalizerInterface`.
pub const UNIQUE_SLUG_NORMALIZER_INTERFACE: &str =
    "League\\CommonMark\\Normalizer\\UniqueSlugNormalizerInterface";

/// `TextNormalizerInterface`.
pub trait TextNormalizerInterface: fmt::Debug + Send {
    /// `normalize($text, $context)`.
    fn normalize(&mut self, text: &str, context: &PhpArray) -> String;

    /// The class name.
    fn class(&self) -> &'static str;

    /// `setConfiguration()` of a `ConfigurationAwareInterface` normalizer.
    ///
    /// # Errors
    ///
    /// When a configuration option cannot be read.
    fn set_configuration(&mut self, configuration: &ReadOnlyConfiguration) -> Result<()> {
        let _ = configuration;
        Ok(())
    }

    /// The normalizer as a `UniqueSlugNormalizerInterface`, if it is one.
    fn as_unique_mut(&mut self) -> Option<&mut dyn UniqueSlugNormalizerInterface> {
        None
    }
}

/// A normalizer as a PHP object, as the `slug_normalizer/instance`
/// option holds it.
#[derive(Debug)]
pub struct NormalizerObject(Mutex<Box<dyn TextNormalizerInterface>>);

impl NormalizerObject {
    /// The object of `normalizer`.
    pub fn new(normalizer: impl TextNormalizerInterface + 'static) -> Self {
        Self(Mutex::new(Box::new(normalizer)))
    }

    /// The object of a boxed normalizer.
    pub fn from_box(normalizer: Box<dyn TextNormalizerInterface>) -> Self {
        Self(Mutex::new(normalizer))
    }

    /// Runs `f` with the normalizer (`None` if a panic poisoned it).
    pub fn with<T>(&self, f: impl FnOnce(&mut dyn TextNormalizerInterface) -> T) -> Option<T> {
        self.0.lock().ok().map(|mut guard| f(guard.as_mut()))
    }
}

impl PhpObject for NormalizerObject {
    fn class(&self) -> &str {
        self.with(|n| n.class())
            .unwrap_or(TEXT_NORMALIZER_INTERFACE)
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        class == TEXT_NORMALIZER_INTERFACE
            || (class == UNIQUE_SLUG_NORMALIZER_INTERFACE
                && self.with(|n| n.as_unique_mut().is_some()).unwrap_or(false))
    }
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
