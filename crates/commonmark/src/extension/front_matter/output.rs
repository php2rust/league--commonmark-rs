//! `RenderedContentWithFrontMatter`: the rendered document and its front
//! matter.
//!
//! Upstream: league/commonmark src/Extension/FrontMatter/Output/RenderedContentWithFrontMatter.php

use std::fmt;
use std::ops::Deref;

use php2rs_compatibility_tools::value::Value;

use super::FrontMatterProviderInterface;
use crate::node::Node;
use crate::output::RenderedContent;

/// `RenderedContentWithFrontMatter` (a `RenderedContent`): converters
/// return it as a [`RenderedContent`]; `try_from()` is `instanceof`.
#[derive(Debug, Clone)]
pub struct RenderedContentWithFrontMatter(RenderedContent);

impl RenderedContentWithFrontMatter {
    /// `new RenderedContentWithFrontMatter($document, $content,
    /// $frontMatter)`: the parsed document, the final HTML and any parsed
    /// front matter.
    pub fn new(document: Node, content: impl Into<String>, front_matter: Value) -> Self {
        Self(RenderedContent::with_front_matter(
            document,
            content,
            front_matter,
        ))
    }
}

impl FrontMatterProviderInterface for RenderedContentWithFrontMatter {
    fn get_front_matter(&self) -> Value {
        self.0.front_matter().cloned().unwrap_or_default()
    }
}

impl Deref for RenderedContentWithFrontMatter {
    type Target = RenderedContent;

    fn deref(&self) -> &RenderedContent {
        &self.0
    }
}

impl From<RenderedContentWithFrontMatter> for RenderedContent {
    fn from(output: RenderedContentWithFrontMatter) -> Self {
        output.0
    }
}

/// `$output instanceof RenderedContentWithFrontMatter`: the output back
/// when it is not one.
impl TryFrom<RenderedContent> for RenderedContentWithFrontMatter {
    type Error = RenderedContent;

    fn try_from(output: RenderedContent) -> Result<Self, RenderedContent> {
        if output.front_matter().is_some() {
            Ok(Self(output))
        } else {
            Err(output)
        }
    }
}

impl fmt::Display for RenderedContentWithFrontMatter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
