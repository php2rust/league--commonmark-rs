//! The table of contents nodes, and the cache that the references to a
//! table of contents share.
//!
//! Upstream: league/commonmark src/Extension/TableOfContents/Node/TableOfContents.php src/Extension/TableOfContents/Node/TableOfContentsPlaceholder.php src/Extension/TableOfContents/Node/TableOfContentsReference.php src/Extension/TableOfContents/TableOfContentsRenderCache.php

#![expect(
    clippy::disallowed_types,
    reason = "the render cache is one object shared by every reference to a table of contents"
)]

use std::cell::RefCell;
use std::rc::Rc;

use crate::extension::common_mark::node::block::{LIST_BLOCK, ListBlock, ListData};
use crate::node::{ABSTRACT_BLOCK, Node, NodeValue};

/// `League\CommonMark\Extension\TableOfContents\Node\TableOfContents`.
pub const TABLE_OF_CONTENTS: &str =
    "League\\CommonMark\\Extension\\TableOfContents\\Node\\TableOfContents";
/// `League\CommonMark\Extension\TableOfContents\Node\TableOfContentsPlaceholder`.
pub const TABLE_OF_CONTENTS_PLACEHOLDER: &str =
    "League\\CommonMark\\Extension\\TableOfContents\\Node\\TableOfContentsPlaceholder";
/// `League\CommonMark\Extension\TableOfContents\Node\TableOfContentsReference`.
pub const TABLE_OF_CONTENTS_REFERENCE: &str =
    "League\\CommonMark\\Extension\\TableOfContents\\Node\\TableOfContentsReference";

/// `TableOfContents`: a `ListBlock` subclass. Its node is a [`ListBlock`]
/// value with this class chain; test for it with
/// `node.is_instance_of(TABLE_OF_CONTENTS)`.
#[derive(Debug, Clone, Copy, Default)]
pub struct TableOfContents;

impl TableOfContents {
    /// The class and its parents.
    pub const CLASS_CHAIN: &'static [&'static str] =
        &[TABLE_OF_CONTENTS, LIST_BLOCK, ABSTRACT_BLOCK];

    /// `new TableOfContents($listData)`.
    pub fn node(list_data: ListData) -> Node {
        ListBlock::subclass_node(list_data, Self::CLASS_CHAIN)
    }
}

/// `TableOfContentsPlaceholder`: where a table of contents goes.
#[derive(Debug, Clone, Copy, Default)]
pub struct TableOfContentsPlaceholder;

impl TableOfContentsPlaceholder {
    /// `new TableOfContentsPlaceholder()`.
    pub fn node() -> Node {
        Node::new(Self)
    }
}

impl NodeValue for TableOfContentsPlaceholder {
    fn class_chain(&self) -> &'static [&'static str] {
        &[TABLE_OF_CONTENTS_PLACEHOLDER, ABSTRACT_BLOCK]
    }
}

/// `TableOfContentsRenderCache` (internal): the rendered HTML of a
/// document's table of contents, so all placeholders can share a single
/// render.
#[derive(Debug, Default)]
pub struct TableOfContentsRenderCache {
    html: RefCell<Option<String>>,
}

impl TableOfContentsRenderCache {
    /// `getHtml()`.
    pub fn get_html(&self) -> Option<String> {
        self.html.borrow().clone()
    }

    /// `setHtml($html)`.
    pub fn set_html(&self, html: String) {
        *self.html.borrow_mut() = Some(html);
    }
}

/// `TableOfContentsReference`: a lightweight stand-in for a placeholder
/// which references the shared table of contents instead of holding a
/// full copy.
#[derive(Debug, Clone)]
pub struct TableOfContentsReference {
    table_of_contents: Node,
    render_cache: Rc<TableOfContentsRenderCache>,
}

impl TableOfContentsReference {
    /// `new TableOfContentsReference($tableOfContents, $renderCache)`.
    pub fn node(table_of_contents: Node, render_cache: Rc<TableOfContentsRenderCache>) -> Node {
        Node::new(Self {
            table_of_contents,
            render_cache,
        })
    }

    /// `getTableOfContents()`.
    pub fn get_table_of_contents(&self) -> Node {
        self.table_of_contents.clone()
    }

    /// `getRenderCache()`.
    pub fn get_render_cache(&self) -> Rc<TableOfContentsRenderCache> {
        Rc::clone(&self.render_cache)
    }
}

impl NodeValue for TableOfContentsReference {
    fn class_chain(&self) -> &'static [&'static str] {
        &[TABLE_OF_CONTENTS_REFERENCE, ABSTRACT_BLOCK]
    }
}
