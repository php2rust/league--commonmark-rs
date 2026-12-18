//! `InvalidFrontMatterException`: front matter that cannot be parsed (the
//! [`Error::InvalidFrontMatter`] variant).
//!
//! Upstream: league/commonmark src/Extension/FrontMatter/Exception/InvalidFrontMatterException.php

use crate::exception::Error;

/// `InvalidFrontMatterException::wrap($t)`.
pub fn wrap(t: Error) -> Error {
    Error::InvalidFrontMatter {
        message: format!("Failed to parse front matter: {}", t.message()),
        previous: Some(Box::new(t)),
    }
}
