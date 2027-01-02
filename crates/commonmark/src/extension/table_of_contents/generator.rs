//! `TableOfContentsGenerator`: a list of links to the headings that have
//! a permalink.
//!
//! Upstream: league/commonmark src/Extension/TableOfContents/TableOfContentsGenerator.php src/Extension/TableOfContents/TableOfContentsGeneratorInterface.php

use php2rs_compatibility_tools::value::Value;

use super::node::TableOfContents;
use super::normalizer::{
    AsIsNormalizerStrategy, FlatNormalizerStrategy, NormalizerStrategyInterface,
    RelativeNormalizerStrategy,
};
use crate::exception::{Error, Result};
use crate::extension::common_mark::node::block::{
    Heading, ListBlock, ListData, ListItem, TYPE_BULLET, TYPE_ORDERED,
};
use crate::extension::common_mark::node::inline::Link;
use crate::extension::heading_permalink::HeadingPermalink;
use crate::node::inline::Newline;
use crate::node::node_iterator::FLAG_BLOCKS_ONLY;
use crate::node::{Node, RAW_MARKUP_CONTAINER_INTERFACE};

/// `TableOfContentsGenerator::STYLE_BULLET`.
pub const STYLE_BULLET: &str = TYPE_BULLET;
/// `TableOfContentsGenerator::STYLE_ORDERED`.
pub const STYLE_ORDERED: &str = TYPE_ORDERED;

/// `TableOfContentsGenerator::NORMALIZE_DISABLED`.
pub const NORMALIZE_DISABLED: &str = "as-is";
/// `TableOfContentsGenerator::NORMALIZE_RELATIVE`.
pub const NORMALIZE_RELATIVE: &str = "relative";
/// `TableOfContentsGenerator::NORMALIZE_FLAT`.
pub const NORMALIZE_FLAT: &str = "flat";

/// `TableOfContentsGeneratorInterface`.
pub trait TableOfContentsGeneratorInterface {
    /// `generate($document)`: the table of contents, or `None` when there
    /// is nothing to list.
    ///
    /// # Errors
    ///
    /// `InvalidConfigurationException` for an invalid style or
    /// normalization strategy.
    fn generate(&self, document: &Node) -> Result<Option<Node>>;
}

/// `TableOfContentsGenerator`.
#[derive(Debug, Clone)]
pub struct TableOfContentsGenerator {
    style: String,
    normalization_strategy: String,
    min_heading_level: i64,
    max_heading_level: i64,
    fragment_prefix: String,
}

impl TableOfContentsGenerator {
    /// `new TableOfContentsGenerator($style, $normalizationStrategy,
    /// $minHeadingLevel, $maxHeadingLevel, $fragmentPrefix)`.
    pub fn new(
        style: &str,
        normalization_strategy: &str,
        min_heading_level: i64,
        max_heading_level: i64,
        fragment_prefix: &str,
    ) -> Self {
        Self {
            style: style.to_owned(),
            normalization_strategy: normalization_strategy.to_owned(),
            min_heading_level,
            max_heading_level,
            fragment_prefix: if fragment_prefix.is_empty() {
                String::new()
            } else {
                format!("{fragment_prefix}-")
            },
        }
    }

    fn create_toc(&self, document: &Node) -> Result<Node> {
        let r#type = if self.style == STYLE_BULLET {
            TYPE_BULLET
        } else if self.style == STYLE_ORDERED {
            TYPE_ORDERED
        } else {
            return Err(Error::InvalidConfiguration(format!(
                "Invalid table of contents list style: \"{}\"",
                self.style
            )));
        };
        let list_data = ListData {
            r#type: r#type.to_owned(),
            ..ListData::default()
        };

        let toc = TableOfContents::node(list_data);

        toc.set_start_line(document.start_line());
        toc.set_end_line(document.end_line());

        Ok(toc)
    }

    /// `getHeadingLinks($document)`: the headings which can be linked to, each
    /// with its slug.
    fn get_heading_links(document: &Node) -> Result<Vec<(Node, String)>> {
        let mut links = Vec::new();
        for node in document
            .iterator(FLAG_BLOCKS_ONLY)
            .filter(Node::is::<Heading>)
        {
            let linked = links.len();
            for child in node.children() {
                if let Some(permalink) = child.downcast::<HeadingPermalink>() {
                    links.push((node.clone(), permalink.get_slug().to_owned()));
                }
            }

            // Only set when the heading has an ID but no anchor node
            let slug = node.data().get_or("heading_permalink/slug", Value::Null)?;
            if let Value::String(slug) = slug
                && links.len() == linked
            {
                links.push((node.clone(), slug.to_string_lossy().into_owned()));
            }
        }
        Ok(links)
    }

    /// `getHeadingText($heading)`.
    ///
    /// Unlike heading slugs, which join the lines as GitHub does, this keeps
    /// line breaks so that words stay apart.
    fn get_heading_text(heading: &Node) -> String {
        let mut text = String::new();
        for node in heading.iterator(0) {
            if node.is::<Newline>() {
                text.push('\n');
            } else if node.is_string_container()
                && !node.is_instance_of(RAW_MARKUP_CONTAINER_INTERFACE)
            {
                text.push_str(&node.literal().unwrap_or_default());
            }
        }
        text
    }

    fn get_normalizer(&self, toc: &Node) -> Result<Box<dyn NormalizerStrategyInterface>> {
        match self.normalization_strategy.as_str() {
            NORMALIZE_DISABLED => Ok(Box::new(AsIsNormalizerStrategy::new(toc))),
            NORMALIZE_RELATIVE => Ok(Box::new(RelativeNormalizerStrategy::new(toc))),
            NORMALIZE_FLAT => Ok(Box::new(FlatNormalizerStrategy::new(toc))),
            _ => Err(Error::InvalidConfiguration(format!(
                "Invalid table of contents normalization strategy: \"{}\"",
                self.normalization_strategy
            ))),
        }
    }
}

impl TableOfContentsGeneratorInterface for TableOfContentsGenerator {
    fn generate(&self, document: &Node) -> Result<Option<Node>> {
        let toc = self.create_toc(document)?;

        let mut normalizer = self.get_normalizer(&toc)?;

        let mut first_heading: Option<Node> = None;

        for (heading, slug) in Self::get_heading_links(document)? {
            let Some(level) = heading.downcast::<Heading>().map(|heading| heading.level) else {
                continue;
            };

            // Skip any headings outside the configured min/max levels
            if level < self.min_heading_level || level > self.max_heading_level {
                continue;
            }

            // Keep track of the first heading we see - we might need this
            // later
            let first_heading = first_heading.get_or_insert_with(|| heading.clone());

            // Keep track of the start and end lines
            toc.set_start_line(first_heading.start_line());
            toc.set_end_line(heading.end_line());

            // Create the new link
            let link = Link::node(
                format!("#{}{slug}", self.fragment_prefix),
                Some(&Self::get_heading_text(&heading)),
                None,
            )?;

            let list_data = toc
                .downcast::<ListBlock>()
                .map_or_else(ListData::default, |toc| toc.list_data.clone());
            let list_item = ListItem::node(list_data);
            list_item.set_start_line(heading.start_line());
            list_item.set_end_line(heading.end_line());
            list_item.append_child(&link)?;

            // Add it to the correct place
            normalizer.add_item(level, &list_item)?;
        }

        // Don't add the TOC if no headings were present
        if !toc.has_children() || first_heading.is_none() {
            return Ok(None);
        }

        Ok(Some(toc))
    }
}
