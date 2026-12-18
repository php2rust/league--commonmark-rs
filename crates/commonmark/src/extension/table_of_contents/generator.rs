//! `TableOfContentsGenerator`: a list of links to the headings that have
//! a permalink.
//!
//! Upstream: league/commonmark src/Extension/TableOfContents/TableOfContentsGenerator.php src/Extension/TableOfContents/TableOfContentsGeneratorInterface.php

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
use crate::node::node_iterator::FLAG_BLOCKS_ONLY;
use crate::node::string_container_helper::get_child_text;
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

    /// The `HeadingPermalink` children of the headings.
    fn get_heading_links(document: &Node) -> Vec<Node> {
        document
            .iterator(FLAG_BLOCKS_ONLY)
            .filter(|node| node.is::<Heading>())
            .flat_map(|node| node.children())
            .filter(|child| child.is::<HeadingPermalink>())
            .collect()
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

        for heading_link in Self::get_heading_links(document) {
            // Make sure this is actually tied to a heading
            let Some(heading) = heading_link.parent() else {
                continue;
            };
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
            let slug = heading_link
                .downcast::<HeadingPermalink>()
                .map(|permalink| permalink.get_slug().to_owned())
                .unwrap_or_default();
            let link = Link::node(
                format!("#{}{slug}", self.fragment_prefix),
                Some(&get_child_text(&heading, &[RAW_MARKUP_CONTAINER_INTERFACE])),
                None,
            )?;

            let list_data = toc
                .downcast::<ListBlock>()
                .map(|toc| toc.list_data.clone())
                .unwrap_or_default();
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
