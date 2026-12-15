//! `RenderedContent`: the rendered document and its output.
//!
//! Upstream: league/commonmark src/Output/RenderedContent.php src/Output/RenderedContentInterface.php

use std::fmt;

use crate::node::Node;

/// `RenderedContent`.
#[derive(Debug, Clone)]
pub struct RenderedContent {
    document: Node,
    content: String,
}

impl RenderedContent {
    /// `new RenderedContent($document, $content)`.
    pub fn new(document: Node, content: impl Into<String>) -> Self {
        Self {
            document,
            content: content.into(),
        }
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
