//! `MarkdownInputWithFrontMatter`: the Markdown after its front matter,
//! and the parsed front matter.
//!
//! Upstream: league/commonmark src/Extension/FrontMatter/Input/MarkdownInputWithFrontMatter.php

use std::ops::Deref;

use php2rs_compatibility_tools::value::Value;

use super::FrontMatterProviderInterface;
use crate::exception::Result;
use crate::input::MarkdownInput;

/// `MarkdownInputWithFrontMatter` (a `MarkdownInput`).
#[derive(Debug, Clone, PartialEq)]
pub struct MarkdownInputWithFrontMatter {
    input: MarkdownInput,
    front_matter: Value,
}

impl MarkdownInputWithFrontMatter {
    /// `new MarkdownInputWithFrontMatter($content, $lineOffset,
    /// $frontMatter)`: the Markdown content without the raw front matter,
    /// the line offset (based on number of front matter lines removed) and
    /// the parsed front matter.
    ///
    /// # Errors
    ///
    /// As [`MarkdownInput::new`].
    pub fn new(content: &str, line_offset: i64, front_matter: Value) -> Result<Self> {
        Ok(Self {
            input: MarkdownInput::new(content.as_bytes(), line_offset)?,
            front_matter,
        })
    }
}

impl FrontMatterProviderInterface for MarkdownInputWithFrontMatter {
    fn get_front_matter(&self) -> Value {
        self.front_matter.clone()
    }
}

impl Deref for MarkdownInputWithFrontMatter {
    type Target = MarkdownInput;

    fn deref(&self) -> &MarkdownInput {
        &self.input
    }
}

/// The `MarkdownInput` part (what `DocumentPreParsedEvent` holds).
impl From<MarkdownInputWithFrontMatter> for MarkdownInput {
    fn from(input: MarkdownInputWithFrontMatter) -> Self {
        input.input
    }
}
