//! `RenderedContent`: the rendered document and its output.
//!
//! Upstream: league/commonmark src/Output/RenderedContent.php src/Output/RenderedContentInterface.php

use std::fmt;

use php2rs_compatibility_tools::value::Value;

use crate::node::Node;

/// `RenderedContent`.
#[derive(Debug, Clone)]
pub struct RenderedContent {
    document: Node,
    content: String,
    /// The front matter of a `RenderedContentWithFrontMatter` (the
    /// `FrontMatter` extension's subclass); `None` for a `RenderedContent`.
    front_matter: Option<Value>,
}

impl RenderedContent {
    /// `new RenderedContent($document, $content)`.
    pub fn new(document: Node, content: impl Into<String>) -> Self {
        Self {
            document,
            content: content.into(),
            front_matter: None,
        }
    }

    /// `new RenderedContentWithFrontMatter($document, $content,
    /// $frontMatter)`, as the extension's type wraps it.
    pub(crate) fn with_front_matter(
        document: Node,
        content: impl Into<String>,
        front_matter: Value,
    ) -> Self {
        Self {
            document,
            content: content.into(),
            front_matter: Some(front_matter),
        }
    }

    /// The front matter of a `RenderedContentWithFrontMatter`.
    pub(crate) const fn front_matter(&self) -> Option<&Value> {
        self.front_matter.as_ref()
    }

    /// `getDocument()`.
    pub const fn get_document(&self) -> &Node {
        &self.document
    }

    /// `getContent()`.
    pub fn get_content(&self) -> &str {
        &self.content
    }
}

impl fmt::Display for RenderedContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.content)
    }
}
