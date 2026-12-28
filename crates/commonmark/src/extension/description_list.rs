//! `DescriptionListExtension`: Markdown Extra style description lists.
//!
//! Upstream: league/commonmark src/Extension/DescriptionList/DescriptionListExtension.php src/Extension/DescriptionList/Node/Description.php src/Extension/DescriptionList/Node/DescriptionList.php src/Extension/DescriptionList/Node/DescriptionTerm.php src/Extension/DescriptionList/Parser/DescriptionStartParser.php src/Extension/DescriptionList/Parser/DescriptionListContinueParser.php src/Extension/DescriptionList/Parser/DescriptionContinueParser.php src/Extension/DescriptionList/Parser/DescriptionTermContinueParser.php src/Extension/DescriptionList/Event/LooseDescriptionHandler.php src/Extension/DescriptionList/Event/ConsecutiveDescriptionListMerger.php src/Extension/DescriptionList/Renderer/DescriptionListRenderer.php src/Extension/DescriptionList/Renderer/DescriptionRenderer.php src/Extension/DescriptionList/Renderer/DescriptionTermRenderer.php

#![expect(
    clippy::disallowed_types,
    reason = "parsers, listeners and renderers are shared like PHP objects by the environment"
)]

use std::iter;
use std::rc::Rc;

use php2rs_compatibility_tools::value::Value;

use crate::environment::{Aware, Environment, ExtensionInterface};
use crate::event::{DOCUMENT_PARSED_EVENT, DocumentParsedEvent};
use crate::exception::Result;
use crate::node::block::Paragraph;
use crate::node::inline::Newline;
use crate::node::node_iterator::FLAG_BLOCKS_ONLY;
use crate::node::{ABSTRACT_BLOCK, Node, NodeValue, TIGHT_BLOCK_INTERFACE};
use crate::parser::block::{
    BlockContinue, BlockContinueParserInterface, BlockStart, BlockStartParserInterface,
    SharedBlockContinueParser, shared,
};
use crate::parser::{Cursor, InlineParserEngine, MarkdownParserState};
use crate::renderer::{ChildNodeRendererInterface, NodeRendererInterface};
use crate::util::html_element::{Closing, Html, HtmlElement, attributes_from_array};

/// `League\CommonMark\Extension\DescriptionList\Node\DescriptionList`.
pub const DESCRIPTION_LIST: &str =
    "League\\CommonMark\\Extension\\DescriptionList\\Node\\DescriptionList";
/// `League\CommonMark\Extension\DescriptionList\Node\DescriptionTerm`.
pub const DESCRIPTION_TERM: &str =
    "League\\CommonMark\\Extension\\DescriptionList\\Node\\DescriptionTerm";
/// `League\CommonMark\Extension\DescriptionList\Node\Description`.
pub const DESCRIPTION: &str = "League\\CommonMark\\Extension\\DescriptionList\\Node\\Description";

/// `DescriptionListExtension`.
#[derive(Debug, Default, Clone, Copy)]
pub struct DescriptionListExtension;

impl ExtensionInterface for DescriptionListExtension {
    fn register(&self, environment: &Environment) -> Result<()> {
        environment
            .add_block_start_parser(Rc::new(DescriptionStartParser), 0)?
            .add_event_listener(
                DOCUMENT_PARSED_EVENT,
                Rc::new(|event| {
                    event
                        .downcast_mut::<DocumentParsedEvent>()
                        .map_or(Ok(()), |event| LooseDescriptionHandler.invoke(event))
                }),
                1001,
            )?
            .add_event_listener(
                DOCUMENT_PARSED_EVENT,
                Rc::new(|event| {
                    event
                        .downcast_mut::<DocumentParsedEvent>()
                        .map_or(Ok(()), |event| {
                            ConsecutiveDescriptionListMerger.invoke(event)
                        })
                }),
                1000,
            )?
            .add_renderer(DESCRIPTION_LIST, Rc::new(DescriptionListRenderer), 0)?
            .add_renderer(DESCRIPTION_TERM, Rc::new(DescriptionTermRenderer), 0)?
            .add_renderer(DESCRIPTION, Rc::new(DescriptionRenderer), 0)?;
        Ok(())
    }
}

/// `DescriptionList`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct DescriptionList;

impl DescriptionList {
    /// `new DescriptionList()`.
    pub fn node() -> Node {
        Node::new(Self)
    }
}

impl NodeValue for DescriptionList {
    fn class_chain(&self) -> &'static [&'static str] {
        &[DESCRIPTION_LIST, ABSTRACT_BLOCK]
    }
}

/// `DescriptionTerm`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct DescriptionTerm;

impl DescriptionTerm {
    /// `new DescriptionTerm()`.
    pub fn node() -> Node {
        Node::new(Self)
    }
}

impl NodeValue for DescriptionTerm {
    fn class_chain(&self) -> &'static [&'static str] {
        &[DESCRIPTION_TERM, ABSTRACT_BLOCK]
    }
}

/// `Description`: a `TightBlockInterface`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Description {
    tight: bool,
}

impl Description {
    /// `new Description($tight)` (not tight by default).
    pub const fn new(tight: bool) -> Self {
        Self { tight }
    }

    /// `new Description($tight)` as a node.
    pub fn node(tight: bool) -> Node {
        Node::new(Self::new(tight))
    }

    /// `isTight()`.
    pub const fn is_tight(&self) -> bool {
        self.tight
    }

    /// `setTight($tight)`.
    pub const fn set_tight(&mut self, tight: bool) {
        self.tight = tight;
    }
}

impl NodeValue for Description {
    fn properties(&self) -> Vec<(&'static str, Value)> {
        vec![("tight", Value::Bool(self.tight))]
    }

    fn class_chain(&self) -> &'static [&'static str] {
        &[DESCRIPTION, ABSTRACT_BLOCK]
    }

    fn interfaces(&self) -> &'static [&'static str] {
        &[TIGHT_BLOCK_INTERFACE]
    }

    fn tight(&self) -> Option<bool> {
        Some(self.tight)
    }

    fn set_tight(&mut self, tight: bool) {
        self.tight = tight;
    }
}

/// `DescriptionStartParser`.
#[derive(Debug, Default, Clone, Copy)]
pub struct DescriptionStartParser;

impl DescriptionStartParser {
    fn split_terms(terms: &str) -> Vec<SharedBlockContinueParser> {
        terms
            .split('\n')
            .map(|term| shared(DescriptionTermContinueParser::new(term)))
            .collect()
    }
}

impl Aware for DescriptionStartParser {}

impl BlockStartParserInterface for DescriptionStartParser {
    fn try_start(
        &self,
        cursor: &mut Cursor,
        parser_state: &MarkdownParserState,
    ) -> Result<Option<BlockStart>> {
        if cursor.is_indented() {
            return Ok(BlockStart::none());
        }

        let start = cursor.get_position();

        cursor.advance_to_next_non_space_or_tab();
        if cursor.match_in_place(r"/\G:[ \t]+/")?.is_none() {
            return Ok(BlockStart::none());
        }

        // Relative to the containing block, whose own markers or indentation
        // come before `start`
        let indentation = cursor.get_position() - start;
        let description = |tight| shared(DescriptionContinueParser::new(tight, indentation));

        let terms = parser_state.get_paragraph_content();

        let active_block = parser_state.get_active_block_parser().borrow().get_block();

        if let Some(terms) = terms.filter(|terms| !terms.is_empty()) {
            // New description; tight; term(s) sitting in pending block that
            // we will replace
            let mut parsers = vec![shared(DescriptionListContinueParser::new())];
            parsers.extend(Self::split_terms(&terms));
            parsers.push(description(true));

            // The list starts where the paragraph did, each term is on its
            // own line, and the description is on this line
            let offsets = i64::try_from(parsers.len() - 2).unwrap_or(i64::MAX);
            let line_offsets = iter::once(None)
                .chain((0..=offsets).rev().map(Some))
                .collect();
            return Ok(Some(
                BlockStart::of(parsers)
                    .at(cursor)
                    .replace_active_block_parser()
                    .with_line_offsets(line_offsets),
            ));
        }

        if active_block.is::<Paragraph>()
            && active_block
                .parent()
                .is_some_and(|parent| parent.is::<Description>())
        {
            // Additional description in the same list as the parent
            // description
            return Ok(Some(BlockStart::of(vec![description(true)]).at(cursor)));
        }

        if active_block
            .last_child()
            .is_some_and(|last| last.is::<Paragraph>())
        {
            // New description; loose; term(s) sitting in previous closed
            // paragraph block
            return Ok(Some(BlockStart::of(vec![description(false)]).at(cursor)));
        }

        let last_matched = parser_state
            .get_last_matched_block_parser()
            .borrow()
            .get_block();
        if last_matched
            .last_child()
            .is_some_and(|last| last.is::<Description>())
        {
            // Additional description after one that ends with another kind of
            // block, such as a list
            return Ok(Some(BlockStart::of(vec![description(true)]).at(cursor)));
        }

        // No preceding terms
        Ok(BlockStart::none())
    }
}

/// `DescriptionListContinueParser`.
#[derive(Debug)]
pub struct DescriptionListContinueParser {
    block: Node,
}

impl Default for DescriptionListContinueParser {
    fn default() -> Self {
        Self::new()
    }
}

impl DescriptionListContinueParser {
    /// `new DescriptionListContinueParser()`.
    pub fn new() -> Self {
        Self {
            block: DescriptionList::node(),
        }
    }
}

impl BlockContinueParserInterface for DescriptionListContinueParser {
    fn get_block(&self) -> Node {
        self.block.clone()
    }

    fn try_continue(
        &mut self,
        cursor: &mut Cursor,
        _active_block_parser: &SharedBlockContinueParser,
    ) -> Result<Option<BlockContinue>> {
        Ok(Some(BlockContinue::at(cursor)))
    }

    fn is_container(&self) -> bool {
        true
    }

    fn can_contain(&self, child_block: &Node) -> bool {
        child_block.is::<DescriptionTerm>() || child_block.is::<Description>()
    }

    fn close_block(&mut self) -> Result<()> {
        if let Some(last_child) = self.block.last_child().filter(Node::is_block) {
            self.block.set_end_line(last_child.end_line());
        }
        Ok(())
    }
}

/// `DescriptionContinueParser`.
#[derive(Debug)]
pub struct DescriptionContinueParser {
    block: Node,
    indentation: i64,
}

impl DescriptionContinueParser {
    /// `new DescriptionContinueParser($tight, $indentation)`.
    pub fn new(tight: bool, indentation: i64) -> Self {
        Self {
            block: Description::node(tight),
            indentation,
        }
    }
}

impl BlockContinueParserInterface for DescriptionContinueParser {
    fn get_block(&self) -> Node {
        self.block.clone()
    }

    fn try_continue(
        &mut self,
        cursor: &mut Cursor,
        _active_block_parser: &SharedBlockContinueParser,
    ) -> Result<Option<BlockContinue>> {
        if cursor.is_blank() {
            if self.block.first_child().is_none() {
                // Blank line after empty item
                return Ok(BlockContinue::none());
            }

            cursor.advance_to_next_non_space_or_tab();

            return Ok(Some(BlockContinue::at(cursor)));
        }

        if cursor.get_indent() >= self.indentation {
            cursor.advance_by(self.indentation, true);

            return Ok(Some(BlockContinue::at(cursor)));
        }

        Ok(BlockContinue::none())
    }

    fn close_block(&mut self) -> Result<()> {
        // Leave out trailing blank lines, as looseness checks compare the line
        // numbers of neighboring blocks
        self.block
            .set_end_line(match self.block.last_child().filter(Node::is_block) {
                Some(last_child) => last_child.end_line(),
                None => self.block.start_line(),
            });

        // A blank line before an additional description, or between two of its
        // blocks, makes it loose, as in Markdown Extra
        if let Some(previous) = self.block.previous().filter(Node::is::<Description>)
            && previous.end_line() != Some(self.block.start_line().unwrap_or(0) - 1)
        {
            self.block.value_mut().set_tight(false);

            return Ok(());
        }

        let mut child = self.block.first_child().filter(Node::is_block);
        while let Some(c) = child {
            let next = c.next();
            if let Some(n) = next.as_ref().filter(|n| n.is_block())
                && c.end_line() != Some(n.start_line().unwrap_or(0) - 1)
                // Neighboring descriptions end up in the same list
                && !(is_description(&c) && is_description(n))
            {
                self.block.value_mut().set_tight(false);

                return Ok(());
            }

            child = next.filter(Node::is_block);
        }
        Ok(())
    }

    fn is_container(&self) -> bool {
        true
    }

    fn can_contain(&self, _child_block: &Node) -> bool {
        true
    }
}

/// `DescriptionTermContinueParser`.
#[derive(Debug)]
pub struct DescriptionTermContinueParser {
    block: Node,
    term: String,
}

impl DescriptionTermContinueParser {
    /// `new DescriptionTermContinueParser($term)`.
    pub fn new(term: &str) -> Self {
        Self {
            block: DescriptionTerm::node(),
            term: term.to_owned(),
        }
    }
}

impl BlockContinueParserInterface for DescriptionTermContinueParser {
    fn get_block(&self) -> Node {
        self.block.clone()
    }

    fn try_continue(
        &mut self,
        _cursor: &mut Cursor,
        _active_block_parser: &SharedBlockContinueParser,
    ) -> Result<Option<BlockContinue>> {
        Ok(Some(BlockContinue::finished()))
    }

    fn has_inlines(&self) -> bool {
        true
    }

    fn parse_inlines(&mut self, inline_parser: &mut InlineParserEngine) -> Result<()> {
        if !self.term.is_empty() {
            inline_parser.parse(&self.term, &self.block)?;
        }
        Ok(())
    }
}

/// `LooseDescriptionHandler`: puts each description in a list, and turns
/// the paragraph before it into terms.
#[derive(Debug, Default, Clone, Copy)]
pub struct LooseDescriptionHandler;

impl LooseDescriptionHandler {
    /// `__invoke($event)`.
    ///
    /// # Errors
    ///
    /// When the tree cannot be changed.
    #[expect(clippy::unused_self, reason = "PHP's __invoke() is a method")]
    pub fn invoke(self, event: &DocumentParsedEvent) -> Result<()> {
        for description in event.get_document().iterator(FLAG_BLOCKS_ONLY) {
            if !description.is::<Description>() {
                continue;
            }

            // Does this description need to be added to a list?
            if !description
                .parent()
                .is_some_and(|parent| parent.is::<DescriptionList>())
            {
                let list = DescriptionList::node();
                list.set_start_line(description.start_line());
                list.set_end_line(description.end_line());
                // Taking any preceding paragraphs with it
                if let Some(paragraph) = description.previous().filter(Node::is::<Paragraph>) {
                    list.set_start_line(paragraph.start_line());
                    list.append_child(&paragraph)?;
                }

                description.replace_with(&list)?;
                list.append_child(&description)?;
            }

            // Is this description preceded by a paragraph that should really
            // be a term?
            let Some(paragraph) = description.previous().filter(Node::is::<Paragraph>) else {
                continue;
            };

            // Convert the paragraph into one or more terms
            let mut term = DescriptionTerm::node();
            paragraph.replace_with(&term)?;

            for child in paragraph.children() {
                if child.is::<Newline>() {
                    let new_term = DescriptionTerm::node();
                    term.insert_after(&new_term)?;
                    term = new_term;
                    continue;
                }

                term.append_child(&child)?;
            }
        }
        Ok(())
    }
}

/// `ConsecutiveDescriptionListMerger`: merges a description list into the
/// one right before it.
#[derive(Debug, Default, Clone, Copy)]
pub struct ConsecutiveDescriptionListMerger;

impl ConsecutiveDescriptionListMerger {
    /// `__invoke($event)`.
    ///
    /// # Errors
    ///
    /// When the tree cannot be changed.
    #[expect(clippy::unused_self, reason = "PHP's __invoke() is a method")]
    pub fn invoke(self, event: &DocumentParsedEvent) -> Result<()> {
        for node in event.get_document().iterator(FLAG_BLOCKS_ONLY) {
            if !node.is::<DescriptionList>() {
                continue;
            }

            let Some(prev) = node.previous().filter(Node::is::<DescriptionList>) else {
                continue;
            };

            // There's another description list behind this one; merge the
            // current one into that
            for child in node.children() {
                prev.append_child(&child)?;
            }

            prev.set_end_line(node.end_line());
            node.detach();
        }
        Ok(())
    }
}

/// Whether `block` is a description or a description list.
pub(crate) fn is_description(block: &Node) -> bool {
    block.is::<Description>() || block.is::<DescriptionList>()
}

/// The element of `node`, with the node's attributes.
fn element(tag: &str, node: &Node, contents: String) -> Html {
    let attributes = attributes_from_array(&node.attributes());
    HtmlElement::new(tag, attributes, contents, Closing::Normal).into()
}

/// `DescriptionListRenderer`.
#[derive(Debug, Default, Clone, Copy)]
pub struct DescriptionListRenderer;

impl Aware for DescriptionListRenderer {}

impl NodeRendererInterface for DescriptionListRenderer {
    fn render(
        &self,
        node: &Node,
        child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(DESCRIPTION_LIST, node)?;

        let separator = child_renderer.get_block_separator()?;

        let children = child_renderer.render_nodes(&node.children())?;
        Ok(Some(element(
            "dl",
            node,
            format!("{separator}{children}{separator}"),
        )))
    }
}

/// `DescriptionRenderer`.
#[derive(Debug, Default, Clone, Copy)]
pub struct DescriptionRenderer;

impl Aware for DescriptionRenderer {}

impl NodeRendererInterface for DescriptionRenderer {
    fn render(
        &self,
        node: &Node,
        child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(DESCRIPTION, node)?;

        Ok(Some(element(
            "dd",
            node,
            child_renderer.render_nodes(&node.children())?,
        )))
    }
}

/// `DescriptionTermRenderer`.
#[derive(Debug, Default, Clone, Copy)]
pub struct DescriptionTermRenderer;

impl Aware for DescriptionTermRenderer {}

impl NodeRendererInterface for DescriptionTermRenderer {
    fn render(
        &self,
        node: &Node,
        child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(DESCRIPTION_TERM, node)?;

        Ok(Some(element(
            "dt",
            node,
            child_renderer.render_nodes(&node.children())?,
        )))
    }
}
