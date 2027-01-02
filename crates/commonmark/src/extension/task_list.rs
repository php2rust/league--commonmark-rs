//! `TaskListExtension`: `[ ]` and `[x]` at the start of a list item become
//! checkboxes.
//!
//! Upstream: league/commonmark src/Extension/TaskList/TaskListExtension.php src/Extension/TaskList/TaskListItemMarker.php src/Extension/TaskList/TaskListItemMarkerParser.php src/Extension/TaskList/TaskListItemMarkerRenderer.php

#![expect(
    clippy::disallowed_types,
    reason = "the parser and the renderer are shared like PHP objects by the environment"
)]

use std::iter;
use std::rc::Rc;

use php2rs_compatibility_tools::value::Value;

use crate::environment::{Aware, Environment, ExtensionInterface};
use crate::exception::Result;
use crate::extension::attributes::Attributes;
use crate::extension::common_mark::node::block::ListItem;
use crate::extension::footnote::node::Footnote;
use crate::node::block::Paragraph;
use crate::node::{ABSTRACT_INLINE, Node, NodeValue};
use crate::parser::InlineParserContext;
use crate::parser::inline::{InlineParserInterface, InlineParserMatch};
use crate::renderer::{
    ChildNodeRendererInterface, NodeRendererInterface, XmlNodeRendererInterface,
};
use crate::util::html_element::{Closing, Html, HtmlElement, attributes_from_array};
use crate::util::regex_helper;

/// `League\CommonMark\Extension\TaskList\TaskListItemMarker`.
pub const TASK_LIST_ITEM_MARKER: &str =
    "League\\CommonMark\\Extension\\TaskList\\TaskListItemMarker";

/// `TaskListExtension`.
#[derive(Debug, Default, Clone, Copy)]
pub struct TaskListExtension;

impl ExtensionInterface for TaskListExtension {
    fn register(&self, environment: &Environment) -> Result<()> {
        environment.add_inline_parser(Rc::new(TaskListItemMarkerParser), 35)?;
        environment.add_renderer(
            TASK_LIST_ITEM_MARKER,
            Rc::new(TaskListItemMarkerRenderer),
            0,
        )?;
        Ok(())
    }
}

/// `TaskListItemMarker`: the checkbox of a task list item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskListItemMarker {
    checked: bool,
}

impl TaskListItemMarker {
    /// `new TaskListItemMarker($isCompleted)`.
    pub const fn new(is_completed: bool) -> Self {
        Self {
            checked: is_completed,
        }
    }

    /// `new TaskListItemMarker($isCompleted)` as a node.
    pub fn node(is_completed: bool) -> Node {
        Node::new(Self::new(is_completed))
    }

    /// `isChecked()`.
    pub const fn is_checked(&self) -> bool {
        self.checked
    }

    /// `setChecked($checked)`.
    pub const fn set_checked(&mut self, checked: bool) {
        self.checked = checked;
    }
}

impl NodeValue for TaskListItemMarker {
    fn properties(&self) -> Vec<(&'static str, Value)> {
        vec![("checked", Value::Bool(self.checked))]
    }

    fn class_chain(&self) -> &'static [&'static str] {
        &[TASK_LIST_ITEM_MARKER, ABSTRACT_INLINE]
    }
}

/// `TaskListItemMarkerParser`.
#[derive(Debug, Default, Clone, Copy)]
pub struct TaskListItemMarkerParser;

impl Aware for TaskListItemMarkerParser {}

impl InlineParserInterface for TaskListItemMarkerParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        InlineParserMatch::regex(r"\[[x \t\x0b\f]\]")
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        let container = inline_context.get_container().clone();

        // The first block of the list item must be a paragraph starting with
        // the marker
        if container.has_children()
            || !(container.is::<Paragraph>()
                && container
                    .parent()
                    .is_some_and(|parent| parent.is::<ListItem>()))
        {
            return Ok(false);
        }

        // Attributes and footnote definitions are moved out of the item after
        // parsing.
        let first_block = iter::successors(container.previous(), Node::previous)
            .all(|previous| previous.is::<Attributes>() || previous.is::<Footnote>());
        if !first_block {
            return Ok(false);
        }

        let cursor = inline_context.get_cursor();
        let old_state = cursor.save_state();
        cursor.advance_by(3, false);

        // The marker must be followed by whitespace before any other content
        let next_is_whitespace = cursor
            .get_current_character()
            .is_some_and(regex_helper::is_whitespace);
        if !next_is_whitespace || cursor.get_next_non_space_character().is_none() {
            cursor.restore_state(old_state);

            return Ok(false);
        }

        let is_checked = inline_context.get_full_match().eq_ignore_ascii_case("[x]");
        container.append_child(&TaskListItemMarker::node(is_checked))?;

        Ok(true)
    }
}

/// `TaskListItemMarkerRenderer`.
#[derive(Debug, Default, Clone, Copy)]
pub struct TaskListItemMarkerRenderer;

impl Aware for TaskListItemMarkerRenderer {}

fn is_checked(node: &Node) -> bool {
    node.downcast::<TaskListItemMarker>()
        .is_some_and(|marker| marker.is_checked())
}

impl NodeRendererInterface for TaskListItemMarkerRenderer {
    fn render(
        &self,
        node: &Node,
        _child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(TASK_LIST_ITEM_MARKER, node)?;

        let attrs = attributes_from_array(&node.attributes());
        let mut checkbox = HtmlElement::new("input", attrs, "", Closing::SelfClosing);

        if is_checked(node) {
            checkbox.set_attribute("checked", "");
        }

        checkbox.set_attribute("disabled", "");
        checkbox.set_attribute("type", "checkbox");

        Ok(Some(checkbox.into()))
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

impl XmlNodeRendererInterface for TaskListItemMarkerRenderer {
    fn get_xml_tag_name(&self, _node: &Node) -> Result<String> {
        Ok("task_list_item_marker".to_owned())
    }

    fn get_xml_attributes(&self, node: &Node) -> Result<Vec<(String, Value)>> {
        Node::assert_instance_of(TASK_LIST_ITEM_MARKER, node)?;

        if is_checked(node) {
            return Ok(vec![("checked".to_owned(), Value::from("checked"))]);
        }

        Ok(Vec::new())
    }
}
