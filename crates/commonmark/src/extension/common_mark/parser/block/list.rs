//! Lists and list items.
//!
//! Upstream: league/commonmark src/Extension/CommonMark/Parser/Block/ListBlockParser.php src/Extension/CommonMark/Parser/Block/ListBlockStartParser.php src/Extension/CommonMark/Parser/Block/ListItemParser.php

use std::cell::RefCell;

use php_value::{Value, ops};

use crate::config::ReadOnlyConfiguration;
use crate::environment::Aware;
use crate::exception::Result;
use crate::extension::common_mark::node::block::{
    DELIM_PAREN, DELIM_PERIOD, ListBlock, ListData, ListItem, TYPE_BULLET, TYPE_ORDERED,
};
use crate::node::Node;
use crate::parser::block::{
    BlockContinue, BlockContinueParserInterface, BlockStart, BlockStartParserInterface,
    ParagraphParser, SharedBlockContinueParser, shared,
};
use crate::parser::{Cursor, MarkdownParserState};
use crate::util::{preg, regex_helper};

/// `ListBlockParser`.
#[derive(Debug)]
pub struct ListBlockParser {
    block: Node,
}

impl ListBlockParser {
    /// `new ListBlockParser($listData)`.
    pub fn new(list_data: ListData) -> Self {
        Self {
            block: ListBlock::node(list_data),
        }
    }

    fn ends_with_blank_line(block: &Node) -> bool {
        block.next().is_some_and(|next| {
            next.is_block() && block.end_line() != Some(next.start_line().unwrap_or(0) - 1)
        })
    }
}

impl BlockContinueParserInterface for ListBlockParser {
    fn get_block(&self) -> Node {
        self.block.clone()
    }

    fn is_container(&self) -> bool {
        true
    }

    fn can_contain(&self, child_block: &Node) -> bool {
        child_block.is::<ListItem>()
    }

    fn try_continue(
        &mut self,
        cursor: &mut Cursor,
        _active_block_parser: &SharedBlockContinueParser,
    ) -> Result<Option<BlockContinue>> {
        // List blocks themselves don't have any markers, only list items. So
        // try to stay in the list. If there is a block start other than list
        // item, canContain makes sure that this list is closed.
        Ok(Some(BlockContinue::at(cursor)))
    }

    fn close_block(&mut self) -> Result<()> {
        let mut item = self.block.first_child().filter(Node::is_block);
        'items: while let Some(current) = item {
            // check for non-final list item ending with blank line:
            if current.next().is_some() && Self::ends_with_blank_line(&current) {
                self.block.value_mut().set_tight(false);
                break;
            }

            // recurse into children of list item, to see if there are spaces
            // between any of them
            let mut subitem = current.first_child().filter(Node::is_block);
            while let Some(sub) = subitem {
                if sub.next().is_some() && Self::ends_with_blank_line(&sub) {
                    self.block.value_mut().set_tight(false);
                    break 'items;
                }

                subitem = sub.next().filter(Node::is_block);
            }

            item = current.next().filter(Node::is_block);
        }

        if let Some(last_child) = self.block.last_child().filter(Node::is_block) {
            self.block.set_end_line(last_child.end_line());
        }
        Ok(())
    }
}

/// `ListBlockStartParser`.
#[derive(Debug, Default)]
pub struct ListBlockStartParser {
    config: RefCell<Option<ReadOnlyConfiguration>>,
    list_marker_regex: RefCell<Option<String>>,
}

impl Aware for ListBlockStartParser {
    fn set_configuration(&self, configuration: &ReadOnlyConfiguration) -> Result<()> {
        *self.config.borrow_mut() = Some(configuration.clone());
        Ok(())
    }
}

impl BlockStartParserInterface for ListBlockStartParser {
    fn try_start(
        &self,
        cursor: &mut Cursor,
        parser_state: &MarkdownParserState,
    ) -> Result<Option<BlockStart>> {
        if cursor.is_indented() {
            return Ok(BlockStart::none());
        }

        // Even a paragraph left empty by reference definitions limits which
        // lists may interrupt it
        let matched = parser_state.get_last_matched_block_parser();
        let in_paragraph = matched.borrow().as_any().is::<ParagraphParser>();
        let Some(list_data) = self.parse_list(cursor, in_paragraph)? else {
            return Ok(BlockStart::none());
        };

        let list_item_parser = shared(ListItemParser::new(list_data.clone()));

        // prepend the list block if needed
        let same_list = {
            let matched = matched.borrow();
            matched.as_any().is::<ListBlockParser>()
                && matched
                    .get_block()
                    .downcast::<ListBlock>()
                    .is_some_and(|block| list_data.equals(&block.list_data))
        };
        if !same_list {
            let list_block_parser = ListBlockParser::new(list_data);
            // We start out with assuming a list is tight. If we find a blank
            // line, we set it to loose later.
            list_block_parser.get_block().value_mut().set_tight(true);

            return Ok(Some(
                BlockStart::of(vec![shared(list_block_parser), list_item_parser]).at(cursor),
            ));
        }

        Ok(Some(BlockStart::of(vec![list_item_parser]).at(cursor)))
    }
}

impl ListBlockStartParser {
    fn parse_list(&self, cursor: &mut Cursor, in_paragraph: bool) -> Result<Option<ListData>> {
        let indent = cursor.get_indent();

        let mut tmp_cursor = cursor.clone();
        tmp_cursor.advance_to_next_non_space_or_tab();
        let rest = tmp_cursor.get_remainder();

        let mut data = ListData {
            marker_offset: indent,
            ..ListData::default()
        };
        let marker_length;
        if preg::is_match(&self.list_marker_regex()?, &rest)? {
            TYPE_BULLET.clone_into(&mut data.r#type);
            data.delimiter = None;
            data.bullet_char = rest.get(..1).map(str::to_owned);
            marker_length = 1;
        } else if let Some(matches) = regex_helper::match_first("/^(\\d{1,9})([.)])/", &rest, 0)?
            .filter(|m| !in_paragraph || m[1].parse::<i64>().ok() == Some(1))
        {
            TYPE_ORDERED.clone_into(&mut data.r#type);
            data.start = Some(matches[1].parse().unwrap_or(0));
            data.delimiter = Some(
                if matches[2] == "." {
                    DELIM_PERIOD
                } else {
                    DELIM_PAREN
                }
                .to_owned(),
            );
            data.bullet_char = None;
            marker_length = i64::try_from(matches[0].len()).unwrap_or(i64::MAX);
        } else {
            return Ok(None);
        }

        // Make sure we have spaces after
        let next_char = tmp_cursor.peek(marker_length);
        if !matches!(next_char, None | Some("\t" | " ")) {
            return Ok(None);
        }

        // If it interrupts paragraph, make sure first line isn't blank
        if in_paragraph
            && regex_helper::match_at(regex_helper::REGEX_NON_SPACE, &rest, marker_length)?
                .is_none_or(|position| position == 0)
        {
            return Ok(None);
        }

        cursor.advance_to_next_non_space_or_tab(); // to start of marker
        cursor.advance_by(marker_length, true); // to end of marker
        data.padding = Self::calculate_list_marker_padding(cursor, marker_length);

        Ok(Some(data))
    }

    fn calculate_list_marker_padding(cursor: &mut Cursor, marker_length: i64) -> i64 {
        let start = cursor.save_state();
        let spaces_start_col = cursor.get_column();

        while cursor.get_column() - spaces_start_col < 5 {
            if !cursor.advance_by_space_or_tab() {
                break;
            }
        }

        let blank_item = cursor.is_at_end();
        let spaces_after_marker = cursor.get_column() - spaces_start_col;

        if !(1..5).contains(&spaces_after_marker) || blank_item {
            cursor.restore_state(start);
            cursor.advance_by_space_or_tab();

            return marker_length + 1;
        }

        marker_length + spaces_after_marker
    }

    fn list_marker_regex(&self) -> Result<String> {
        if let Some(regex) = self.list_marker_regex.borrow().as_ref() {
            return Ok(regex.clone());
        }

        // No configuration given - use the defaults
        let regex = match self.config.borrow().as_ref() {
            None => "/^[*+-]/".to_owned(),
            Some(config) => {
                let markers: Vec<u8> = match config.get("commonmark/unordered_list_markers")? {
                    Value::Array(markers) => markers
                        .iter()
                        .filter_map(|(_, marker)| ops::to_string(marker).ok())
                        .flat_map(|marker| marker.as_bytes().to_vec())
                        .collect(),
                    _ => Vec::new(),
                };
                let quoted = php2rust_regex::preg_quote(&markers, Some(b'/'));
                format!("/^[{}]/", String::from_utf8_lossy(&quoted))
            }
        };
        *self.list_marker_regex.borrow_mut() = Some(regex.clone());
        Ok(regex)
    }
}

/// `ListItemParser`.
#[derive(Debug)]
pub struct ListItemParser {
    block: Node,
    content_indent: i64,
}

impl ListItemParser {
    /// `new ListItemParser($listData)`.
    pub fn new(list_data: ListData) -> Self {
        let content_indent = list_data.marker_offset + list_data.padding;
        Self {
            block: ListItem::node(list_data),
            content_indent,
        }
    }
}

impl BlockContinueParserInterface for ListItemParser {
    fn get_block(&self) -> Node {
        self.block.clone()
    }

    fn is_container(&self) -> bool {
        true
    }

    fn can_contain(&self, child_block: &Node) -> bool {
        !child_block.is::<ListItem>()
    }

    fn try_continue(
        &mut self,
        cursor: &mut Cursor,
        _active_block_parser: &SharedBlockContinueParser,
    ) -> Result<Option<BlockContinue>> {
        if cursor.is_blank() {
            if self.block.first_child().is_none() {
                // Blank line after empty list item
                return Ok(BlockContinue::none());
            }

            cursor.advance_to_next_non_space_or_tab();

            return Ok(Some(BlockContinue::at(cursor)));
        }

        if cursor.get_indent() >= self.content_indent {
            cursor.advance_by(self.content_indent, true);

            return Ok(Some(BlockContinue::at(cursor)));
        }

        // Note: We'll hit this case for lazy continuation lines, they will get
        // added later.
        Ok(BlockContinue::none())
    }

    fn close_block(&mut self) -> Result<()> {
        if let Some(last_child) = self.block.last_child().filter(Node::is_block) {
            self.block.set_end_line(last_child.end_line());
        } else {
            // Empty list item
            self.block.set_end_line(self.block.start_line());
        }
        Ok(())
    }
}
