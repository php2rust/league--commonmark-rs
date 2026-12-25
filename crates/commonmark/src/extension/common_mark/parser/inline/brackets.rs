//! Links and images: the `[` and `![` openers and the `]` closer.
//!
//! Upstream: league/commonmark src/Extension/CommonMark/Parser/Inline/OpenBracketParser.php src/Extension/CommonMark/Parser/Inline/BangParser.php src/Extension/CommonMark/Parser/Inline/CloseBracketParser.php

use std::cell::RefCell;

use php2rs_compatibility_tools::value::Value;

use crate::delimiter::StackBottom;
use crate::environment::{Aware, WeakEnvironment};
use crate::exception::{Error, Result};
use crate::extension::common_mark::node::inline::{LINK, Link};
use crate::node::inline::Text;
use crate::node::{Node, adjacent_text_merger};
use crate::parser::inline::{InlineParserInterface, InlineParserMatch};
use crate::parser::{Cursor, InlineParserContext};
use crate::reference::{Reference, SharedReferenceMap};
use crate::util::{link_parser_helper, preg, regex_helper};

/// `OpenBracketParser`.
#[derive(Debug, Default, Clone, Copy)]
pub struct OpenBracketParser;

impl Aware for OpenBracketParser {}

impl InlineParserInterface for OpenBracketParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        InlineParserMatch::string("[")
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        inline_context.get_cursor().advance_by(1, false);
        let node = Text::node_with_delim("[");
        inline_context.get_container().append_child(&node)?;

        // Add entry to stack for this opener
        let position = inline_context.get_cursor().get_position();
        inline_context
            .get_delimiter_stack()
            .add_bracket(node, position, false);

        Ok(true)
    }
}

/// `BangParser`.
#[derive(Debug, Default, Clone, Copy)]
pub struct BangParser;

impl Aware for BangParser {}

impl InlineParserInterface for BangParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        InlineParserMatch::string("![")
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        inline_context.get_cursor().advance_by(2, false);
        let node = Text::node_with_delim("![");
        inline_context.get_container().append_child(&node)?;

        // Add entry to stack for this opener
        let position = inline_context.get_cursor().get_position();
        inline_context
            .get_delimiter_stack()
            .add_bracket(node, position, true);

        Ok(true)
    }
}

/// `CloseBracketParser`.
#[derive(Debug, Default)]
pub struct CloseBracketParser {
    environment: RefCell<WeakEnvironment>,
}

/// What the closer found: a destination and a title.
struct LinkTarget {
    url: String,
    title: String,
}

impl Aware for CloseBracketParser {
    fn set_environment(&self, environment: &WeakEnvironment) {
        *self.environment.borrow_mut() = environment.clone();
    }
}

impl InlineParserInterface for CloseBracketParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        InlineParserMatch::string("]")
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        // Look through stack of delimiters for a [ or !
        let Some(opener) = inline_context.get_delimiter_stack().get_last_bracket() else {
            return Ok(false);
        };
        let opener_node = opener.get_node().clone();
        let opener_image = opener.is_image();
        let opener_active = opener.is_active();
        let opener_has_next = opener.has_next();
        let opener_position = opener.get_position();

        if !opener_image && !opener_active {
            // no matched opener; remove from stack
            inline_context.get_delimiter_stack().remove_bracket();

            return Ok(false);
        }

        let reference_map = inline_context.get_reference_map();
        let cursor = inline_context.get_cursor();

        let start_pos = cursor.get_position();
        let previous_state = cursor.save_state();

        cursor.advance_by(1, false);

        // Check to see if we have a link/image

        // Inline link?
        let mut reference = None;
        let link = if let Some(result) = Self::try_parse_inline_link_and_title(cursor)? {
            result
        } else if let Some(found) = Self::try_parse_reference(
            cursor,
            &reference_map,
            opener_has_next,
            opener_position,
            start_pos,
        )? {
            let link = LinkTarget {
                url: found.get_destination().to_owned(),
                title: found.get_title().to_owned(),
            };
            reference = Some(found);
            link
        } else {
            // No match; remove this opener from stack
            cursor.restore_state(previous_state);
            inline_context.get_delimiter_stack().remove_bracket();

            return Ok(false);
        };

        let inline = Self::create_inline(link.url, link.title, opener_image, reference)?;
        opener_node.replace_with(&inline)?;
        while let Some(label) = inline.next() {
            // Is there a Mention or Link contained within this link?
            // CommonMark does not allow nested links, so we'll restore the
            // original text.
            if label.is_instance_of(LINK) {
                for child in label.children() {
                    label.insert_before(&child)?;
                }

                label.detach();
            } else {
                inline.append_child(&label)?;
            }
        }

        // Process delimiters such as emphasis inside link/image
        let processors = self
            .environment
            .borrow()
            .upgrade()
            .ok_or_else(|| {
                Error::Php {
                    class: "Error",
                    message: "Typed property League\\CommonMark\\Extension\\CommonMark\\Parser\\Inline\\CloseBracketParser::$environment must not be accessed before initialization".to_owned(),
                }
            })?
            .get_delimiter_processors()?;
        let delimiter_stack = inline_context.get_delimiter_stack();
        let stack_bottom = StackBottom::Position(opener_position);
        delimiter_stack.process_delimiters(stack_bottom, &processors)?;
        delimiter_stack.remove_bracket();
        delimiter_stack.remove_all(stack_bottom);

        // Merge any adjacent Text nodes together
        adjacent_text_merger::merge_child_nodes(&inline);

        // processEmphasis will remove this and later delimiters.
        // Now, for a link, we also remove earlier link openers (no links in
        // links)
        if !opener_image {
            inline_context
                .get_delimiter_stack()
                .deactivate_link_openers();
        }

        Ok(true)
    }
}

impl CloseBracketParser {
    fn try_parse_inline_link_and_title(cursor: &mut Cursor) -> Result<Option<LinkTarget>> {
        if cursor.get_current_character() != Some("(") {
            return Ok(None);
        }

        let previous_state = cursor.save_state();

        cursor.advance_by(1, false);
        skip_spaces_tabs_and_newline(cursor);
        let Some(dest) = link_parser_helper::parse_link_destination(cursor)? else {
            cursor.restore_state(previous_state);

            return Ok(None);
        };

        skip_spaces_tabs_and_newline(cursor);
        let previous_character = cursor.peek(-1).unwrap_or("").to_owned();

        // make sure there's a space before the title:
        let title = if preg::is_match(regex_helper::REGEX_WHITESPACE_CHAR, &previous_character)? {
            link_parser_helper::parse_link_title(cursor)?.unwrap_or_default()
        } else {
            String::new()
        };

        skip_spaces_tabs_and_newline(cursor);

        if cursor.get_current_character() != Some(")") {
            cursor.restore_state(previous_state);

            return Ok(None);
        }

        cursor.advance_by(1, false);

        Ok(Some(LinkTarget { url: dest, title }))
    }

    fn try_parse_reference(
        cursor: &mut Cursor,
        reference_map: &SharedReferenceMap,
        opener_has_next: bool,
        opener_position: i64,
        start_pos: i64,
    ) -> Result<Option<Reference>> {
        let save_pos = cursor.save_state();
        let before_label = cursor.get_position();
        let n = link_parser_helper::parse_link_label(cursor)?;
        let (start, length) = if n > 2 {
            (before_label + 1, n - 2)
        } else if !opener_has_next {
            // Empty or missing second label means to use the first label as
            // the reference. The reference must not contain a bracket. If we
            // know there's a bracket, we don't even bother checking it.
            let start = opener_position;
            let length = start_pos - start;
            // spec: A link label can have at most 999 characters inside the
            // square brackets. ReferenceParser::parseLabel() enforces that
            // when storing definitions, so a longer span here cannot possibly
            // match one. Rejecting it up-front - before copying and
            // normalizing the span - is what keeps deeply-nested brackets
            // from being quadratic.
            if length > 999 {
                cursor.restore_state(save_pos);

                return Ok(None);
            }
            (start, length)
        } else {
            cursor.restore_state(save_pos);

            return Ok(None);
        };

        let reference_label = cursor.get_substring(start, Some(length));

        if n == 0 {
            // If shortcut reference link, rewind before spaces we skipped
            cursor.restore_state(save_pos);
        }

        Ok(reference_map.borrow_mut().get(&reference_label))
    }

    fn create_inline(
        url: String,
        title: String,
        is_image: bool,
        reference: Option<Reference>,
    ) -> Result<Node> {
        let inline = if is_image {
            Link::image(url, None, Some(title))?
        } else {
            Link::node(url, None, Some(title))?
        };

        if let Some(reference) = reference {
            inline
                .data_mut()
                .set("reference", Value::new_object(reference))?;
        }

        Ok(inline)
    }
}

/// Skips the spaces, tabs, and up to one newline that may separate the
/// components of an inline link.
fn skip_spaces_tabs_and_newline(cursor: &mut Cursor) {
    cursor.advance_to_next_non_space_or_tab();
    if cursor.get_current_character() == Some("\n") {
        cursor.advance();
        cursor.advance_to_next_non_space_or_tab();
    }
}
