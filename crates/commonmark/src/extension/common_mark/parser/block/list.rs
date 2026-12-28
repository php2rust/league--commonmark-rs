//! Lists and list items.
//!
//! Upstream: league/commonmark src/Extension/CommonMark/Parser/Block/ListBlockParser.php src/Extension/CommonMark/Parser/Block/ListBlockStartParser.php src/Extension/CommonMark/Parser/Block/ListItemParser.php

use std::cell::RefCell;
use std::collections::HashSet;

use php2rs_compatibility_tools::value::{Value, ops};

use crate::config::ReadOnlyConfiguration;
use crate::environment::Aware;
use crate::exception::Result;
use crate::extension::common_mark::node::block::{
    DELIM_PAREN, DELIM_PERIOD, ListBlock, ListData, ListItem, TYPE_BULLET, TYPE_ORDERED,
};
use crate::extension::description_list;
use crate::node::Node;
use crate::parser::block::{
    BlockContinue, BlockContinueParserInterface, BlockStart, BlockStartParserInterface,
    ParagraphParser, SharedBlockContinueParser, shared,
};
use crate::parser::{Cursor, MarkdownParserState};
use crate::util::regex_helper;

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
            next.is_block()
                && block.end_line() != Some(next.start_line().unwrap_or(0) - 1)
                // Neighboring descriptions end up in the same list, so the
                // blank line is inside that list
                && !(description_list::is_description(block)
                    && description_list::is_description(&next))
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
    bullet_markers: RefCell<Option<HashSet<char>>>,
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

        // Match in place to avoid copying the rest of the line at each nesting
        // level. Each skipped space or tab occupies one byte, regardless of its
        // column width.
        let position = cursor.get_next_non_space_position();
        let offset = cursor.get_byte_position()
            + usize::try_from(position - cursor.get_position()).unwrap_or(0);
        let marker = cursor
            .get_next_non_space_character()
            .and_then(|c| c.chars().next());
        let rest = cursor.get_line().get(offset..).unwrap_or("");

        let mut data = ListData {
            marker_offset: indent,
            ..ListData::default()
        };
        let marker_length;
        let marker_bytes;
        if let Some(marker) = marker
            && self.is_bullet_marker(marker)?
        {
            TYPE_BULLET.clone_into(&mut data.r#type);
            data.delimiter = None;
            data.bullet_char = Some(marker.to_string());
            marker_length = 1;
            marker_bytes = marker.len_utf8();
        } else if let Some(matches) = regex_helper::match_first("/^(\\d{1,9})([.)])/", rest, 0)?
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
            marker_bytes = matches[0].len();
            marker_length = i64::try_from(marker_bytes).unwrap_or(i64::MAX);
        } else {
            return Ok(None);
        }

        // Make sure we have spaces after
        let next_char = cursor.get_character(Some(position + marker_length));
        if !matches!(next_char, None | Some("\t" | " ")) {
            return Ok(None);
        }

        // An empty list item cannot interrupt a paragraph.
        if in_paragraph
            && rest
                .bytes()
                .skip(marker_bytes)
                .all(|b| matches!(b, b' ' | b'\t' | b'\x0c' | b'\x0b' | b'\r' | b'\n'))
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

    /// Whether `marker` starts a bullet list item. Each configured string
    /// contributes every character it contains.
    fn is_bullet_marker(&self, marker: char) -> Result<bool> {
        if let Some(markers) = self.bullet_markers.borrow().as_ref() {
            return Ok(markers.contains(&marker));
        }

        let markers: HashSet<char> = match self.config.borrow().as_ref() {
            // No configuration given - use the defaults
            None => HashSet::from(['*', '+', '-']),
            Some(config) => match config.get("commonmark/unordered_list_markers")? {
                Value::Array(markers) => markers
                    .iter()
                    .filter_map(|(_, marker)| ops::to_string(marker).ok())
                    .flat_map(|marker| marker.to_string_lossy().chars().collect::<Vec<_>>())
                    .collect(),
                _ => HashSet::new(),
            },
        };
        let is_marker = markers.contains(&marker);
        *self.bullet_markers.borrow_mut() = Some(markers);
        Ok(is_marker)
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
