//! `TableOfContentsBuilder`: puts the table of contents in the document.
//!
//! Upstream: league/commonmark src/Extension/TableOfContents/TableOfContentsBuilder.php

#![expect(
    clippy::disallowed_types,
    reason = "the render cache is one object shared by every reference to a table of contents"
)]

use std::rc::Rc;

use php2rs_compatibility_tools::value::{Value, ops};

use super::generator::{TableOfContentsGenerator, TableOfContentsGeneratorInterface};
use super::node::{
    TABLE_OF_CONTENTS_PLACEHOLDER, TableOfContentsReference, TableOfContentsRenderCache,
};
use crate::config::{ReadOnlyConfiguration, invalid_configuration_for_option};
use crate::environment::Aware;
use crate::event::{DocumentParsedEvent, DocumentPreRenderEvent};
use crate::exception::Result;
use crate::extension::common_mark::node::block::{Heading, ListItem};
use crate::extension::common_mark::node::inline::Link;
use crate::extension::heading_permalink::HeadingPermalink;
use crate::node::Node;
use crate::node::node_iterator::FLAG_BLOCKS_ONLY;
use crate::renderer::ConfigurationSlot;

/// `TableOfContentsBuilder::POSITION_TOP`.
pub const POSITION_TOP: &str = "top";
/// `TableOfContentsBuilder::POSITION_BEFORE_HEADINGS`.
pub const POSITION_BEFORE_HEADINGS: &str = "before-headings";
/// `TableOfContentsBuilder::POSITION_PLACEHOLDER`.
pub const POSITION_PLACEHOLDER: &str = "placeholder";

/// Copies averaging more than this many bytes per entry are charged for their
/// size instead.
const BYTES_PER_ENTRY: usize = 500;

const CLASS: &str = "League\\CommonMark\\Extension\\TableOfContents\\TableOfContentsBuilder";

/// `(string) $value`.
fn to_string(value: &Value) -> String {
    ops::to_string(value).map_or_default(|s| s.to_string_lossy().into_owned())
}

/// `TableOfContentsBuilder`.
#[derive(Debug, Default)]
pub struct TableOfContentsBuilder {
    config: ConfigurationSlot,
}

impl Aware for TableOfContentsBuilder {
    fn set_configuration(&self, configuration: &ReadOnlyConfiguration) -> Result<()> {
        self.config.set(configuration);
        Ok(())
    }
}

impl TableOfContentsBuilder {
    fn get(&self, key: &str) -> Result<Value> {
        self.config.get(CLASS, key)
    }

    /// `onDocumentParsed($event)`.
    ///
    /// # Errors
    ///
    /// `InvalidConfigurationException` for an invalid `position`, style or
    /// normalization, or when the tree cannot be changed.
    pub fn on_document_parsed(&self, event: &DocumentParsedEvent) -> Result<()> {
        let document = event.get_document();

        let generator = TableOfContentsGenerator::new(
            &to_string(&self.get("table_of_contents/style")?),
            &to_string(&self.get("table_of_contents/normalize")?),
            ops::to_int(&self.get("table_of_contents/min_heading_level")?),
            ops::to_int(&self.get("table_of_contents/max_heading_level")?),
            &to_string(&self.get("heading_permalink/fragment_prefix")?),
        );

        let Some(toc) = generator.generate(document)? else {
            // No linkable headers exist, so no TOC could be generated
            return Ok(());
        };

        // Add custom CSS class(es), if defined
        let class = self.get("table_of_contents/html_class")?;
        if !class.is_null() {
            toc.data_mut().append("attributes/class", class)?;
        }

        // Add the TOC to the Document
        let position = self.get("table_of_contents/position")?;
        match &position {
            Value::String(p) if p.as_bytes() == POSITION_TOP.as_bytes() => {
                document.prepend_child(&toc)
            }
            Value::String(p) if p.as_bytes() == POSITION_BEFORE_HEADINGS.as_bytes() => {
                Self::insert_before_first_linked_heading(document, &toc)
            }
            Value::String(p) if p.as_bytes() == POSITION_PLACEHOLDER.as_bytes() => {
                self.replace_placeholders(document, &toc)
            }
            _ => Err(invalid_configuration_for_option(
                "table_of_contents/position",
                &position,
                None,
            )),
        }
    }

    fn insert_before_first_linked_heading(document: &Node, toc: &Node) -> Result<()> {
        for node in document.iterator(FLAG_BLOCKS_ONLY) {
            if !node.is::<Heading>() {
                continue;
            }

            if node.data().has("heading_permalink/slug")?
                || node.children().iter().any(Node::is::<HeadingPermalink>)
            {
                return node.insert_before(toc);
            }
        }

        Ok(())
    }

    fn replace_placeholders(&self, document: &Node, toc: &Node) -> Result<()> {
        let max_entries = match self.get("table_of_contents/max_placeholder_entries")? {
            Value::Null => None,
            value => Some(ops::to_int(&value)),
        };
        let per_copy = if max_entries.is_some() {
            Self::get_cost_per_copy(toc)
        } else {
            0
        };
        let cache = Rc::new(TableOfContentsRenderCache::default());
        let mut entries: i64 = 0;
        let mut anchored = false;

        for node in document.iterator(FLAG_BLOCKS_ONLY) {
            // Add the block once we find a placeholder
            if !node.is_instance_of(TABLE_OF_CONTENTS_PLACEHOLDER) {
                continue;
            }

            // Leave any remaining placeholders as-is once the entry budget
            // is spent
            if let Some(max_entries) = max_entries
                && entries.saturating_add(per_copy) > max_entries
            {
                continue;
            }

            // The first placeholder receives the table of contents itself,
            // so that it remains part of the document; the rest share the
            // single result of rendering it
            if anchored {
                node.replace_with(&TableOfContentsReference::node(
                    toc.clone(),
                    Rc::clone(&cache),
                ))?;
            } else {
                node.replace_with(toc)?;
                anchored = true;
            }

            entries = entries.saturating_add(per_copy);
        }

        Ok(())
    }

    /// `onDocumentPreRender($event)`: outside HTML, each reference becomes
    /// a complete copy of the table of contents.
    ///
    /// # Errors
    ///
    /// When the tree cannot be changed.
    pub fn on_document_pre_render(event: &DocumentPreRenderEvent) -> Result<()> {
        // The shared references are an HTML rendering optimization; other
        // formats (like XML) walk the node tree directly and expect
        // complete copies
        if event.get_format() == "html" {
            return Ok(());
        }

        for node in event.get_document().iterator(FLAG_BLOCKS_ONLY) {
            let Some(toc) = node
                .downcast::<TableOfContentsReference>()
                .map(|reference| reference.get_table_of_contents())
            else {
                continue;
            };

            node.replace_with(&toc.deep_clone())?;
        }

        Ok(())
    }

    /// Counts the entries, unless they're so long that counting them wouldn't
    /// bound the size of the output.
    fn get_cost_per_copy(toc: &Node) -> i64 {
        let mut entries = 0;
        let mut bytes = 0;
        for node in toc.iterator(0) {
            if node.is::<ListItem>() {
                entries += 1;
            } else if let Some(link) = node.downcast::<Link>() {
                bytes += link.url.len();
            } else if node.is_string_container() {
                bytes += node.literal().map_or(0, |literal| literal.len());
            }
        }

        i64::try_from(bytes.div_ceil(BYTES_PER_ENTRY).max(entries)).unwrap_or(i64::MAX)
    }
}
