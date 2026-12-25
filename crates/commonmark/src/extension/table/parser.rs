//! The table parsers.
//!
//! Upstream: league/commonmark src/Extension/Table/TableParser.php src/Extension/Table/TableStartParser.php

use std::{iter, mem};

use php2rs_compatibility_tools::value::{Value, ops};

use super::node::{
    ALIGN_CENTER, ALIGN_LEFT, ALIGN_RIGHT, TYPE_BODY, TYPE_DATA, TYPE_HEAD, TYPE_HEADER, Table,
    TableCell, TableRow, TableSection,
};
use crate::environment::Aware;
use crate::exception::Result;
use crate::node::Node;
use crate::parser::block::paragraph_parser::ParagraphParser;
use crate::parser::block::{
    BlockContinue, BlockContinueParserInterface, BlockStart, BlockStartParserInterface,
    SharedBlockContinueParser, shared,
};
use crate::parser::{Cursor, InlineParserEngine, MarkdownParserState};
use crate::util::mb;

/// `TableParser::DEFAULT_MAX_AUTOCOMPLETED_CELLS`.
pub const DEFAULT_MAX_AUTOCOMPLETED_CELLS: i64 = 10_000;

/// The data key of the document that counts the cells added to its tables.
const AUTOCOMPLETED_CELLS: &str = "table_extension/autocompleted_cells";

/// `TableParser`.
#[derive(Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "the fields of PHP's TableParser"
)]
pub struct TableParser {
    block: Node,
    body_lines: Vec<String>,
    columns: Vec<Option<&'static str>>,
    header_cells: Vec<String>,
    next_is_separator_line: bool,
    max_autocompleted_cells: i64,
    can_have_lazy_continuation_lines: bool,
}

impl TableParser {
    /// `new TableParser($columns, $headerCells, $remainingAutocompletedCells)`.
    pub fn new(
        columns: Vec<Option<&'static str>>,
        header_cells: Vec<String>,
        remaining_autocompleted_cells: i64,
    ) -> Self {
        Self {
            block: Table::node(),
            body_lines: Vec::new(),
            columns,
            header_cells,
            next_is_separator_line: true,
            max_autocompleted_cells: remaining_autocompleted_cells,
            can_have_lazy_continuation_lines: false,
        }
    }

    fn parse_cell(
        &self,
        cell: &str,
        column: usize,
        inline_parser: &InlineParserEngine,
    ) -> Result<Node> {
        let align = self.columns.get(column).copied().flatten();
        let table_cell = TableCell::node(TYPE_DATA, align);

        if !cell.is_empty() {
            inline_parser.parse(mb::trim(cell), &table_cell)?;
        }

        Ok(table_cell)
    }

    /// `TableParser::split($line)`: the cells of a row. An escaped pipe
    /// does not end a cell.
    pub fn split(line: &str) -> Vec<String> {
        let line = mb::trim(line);
        let line = line.strip_prefix('|').unwrap_or(line);

        let mut cells = Vec::new();
        let mut sb = String::new();

        let mut chars = line.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '\\' => {
                    if chars.peek() == Some(&'|') {
                        // Pipe is special for table parsing. An escaped pipe
                        // doesn't result in a new cell, but is passed down to
                        // inline parsing as an unescaped pipe.
                        sb.push('|');
                        chars.next();
                    } else {
                        // Preserve backslash before other characters or at
                        // end of line.
                        sb.push('\\');
                    }
                }
                '|' => cells.push(mem::take(&mut sb)),
                _ => sb.push(c),
            }
        }

        if !sb.is_empty() {
            cells.push(sb);
        }

        cells
    }
}

impl BlockContinueParserInterface for TableParser {
    fn get_block(&self) -> Node {
        self.block.clone()
    }

    fn can_have_lazy_continuation_lines(&self) -> bool {
        self.can_have_lazy_continuation_lines
    }

    fn try_continue(
        &mut self,
        cursor: &mut Cursor,
        _active_block_parser: &SharedBlockContinueParser,
    ) -> Result<Option<BlockContinue>> {
        // Every row is added as a lazy continuation line, like a paragraph
        // line. A line with only a pipe has no cells, so it ends the table.
        self.can_have_lazy_continuation_lines =
            cursor.get_remainder().trim_matches([' ', '\t']) != "|";

        Ok(BlockContinue::none())
    }

    fn add_line(&mut self, line: &str) -> Result<()> {
        self.can_have_lazy_continuation_lines = false;

        if self.next_is_separator_line {
            self.next_is_separator_line = false;
        } else {
            self.body_lines.push(line.to_owned());
        }
        Ok(())
    }

    fn has_inlines(&self) -> bool {
        true
    }

    fn parse_inlines(&mut self, inline_parser: &mut InlineParserEngine) -> Result<()> {
        let header_columns = self.header_cells.len();

        let head = TableSection::node(TYPE_HEAD);
        self.block.append_child(&head)?;

        let header_row = TableRow::node();
        head.append_child(&header_row)?;
        for (i, cell) in self.header_cells.iter().enumerate() {
            let table_cell = self.parse_cell(cell, i, inline_parser)?;
            if let Some(mut value) = table_cell.downcast_mut::<TableCell>() {
                value.set_type(TYPE_HEADER);
            }
            header_row.append_child(&table_cell)?;
        }

        // The limit applies to the whole document; otherwise many small tables
        // could each use all of it
        let root = iter::successors(Some(self.block.clone()), Node::parent)
            .last()
            .unwrap_or_else(|| self.block.clone());
        let mut autocompleted_cells =
            ops::to_int(&root.data().get_or(AUTOCOMPLETED_CELLS, Value::Int(0))?);

        let mut body: Option<Node> = None;
        let body_lines = mem::take(&mut self.body_lines);
        for row_line in &body_lines {
            let cells = Self::split(row_line);
            let row = TableRow::node();

            // Body can not have more columns than head
            for i in 0..header_columns {
                // It can have less columns though, in which case we'll
                // autocomplete the empty ones (up to some limit)
                if cells.get(i).is_none() {
                    autocompleted_cells += 1;
                    if autocompleted_cells > self.max_autocompleted_cells {
                        // Too many cells were auto-completed, so leave this
                        // row short rather than dropping its content
                        break;
                    }
                }

                let cell = cells.get(i).map_or("", String::as_str);
                let table_cell = self.parse_cell(cell, i, inline_parser)?;
                row.append_child(&table_cell)?;
            }

            if body.is_none() {
                // It's valid to have a table without body. In that case,
                // don't add an empty TableBody node.
                let new_body = TableSection::node(TYPE_BODY);
                self.block.append_child(&new_body)?;
                body = Some(new_body);
            }
            let Some(body) = &body else {
                continue;
            };

            body.append_child(&row)?;
        }
        self.body_lines = body_lines;

        let used = autocompleted_cells.min(self.max_autocompleted_cells);
        root.data_mut().set(AUTOCOMPLETED_CELLS, Value::Int(used))
    }
}

/// `TableStartParser`.
#[derive(Debug, Clone, Copy)]
pub struct TableStartParser {
    max_autocompleted_cells: i64,
}

impl Default for TableStartParser {
    fn default() -> Self {
        Self::new(DEFAULT_MAX_AUTOCOMPLETED_CELLS)
    }
}

impl TableStartParser {
    /// `new TableStartParser($maxAutocompletedCells)`.
    pub const fn new(max_autocompleted_cells: i64) -> Self {
        Self {
            max_autocompleted_cells,
        }
    }

    /// The alignments of the columns of a delimiter row, or none when the
    /// line is not one.
    fn parse_separator(cursor: &Cursor) -> Vec<Option<&'static str>> {
        let line = cursor.get_remainder();
        let line = line.as_bytes();
        let length = line.len();

        let mut columns = Vec::new();
        let mut pipes = 0;
        // Need at least one pipe or colon: a row of only dashes is a setext
        // heading underline or a thematic break
        let mut valid = false;

        let mut i = 0;
        while i < length {
            match line[i] {
                b'|' => {
                    i += 1;
                    pipes += 1;
                    if pipes > 1 {
                        // More than one adjacent pipe not allowed
                        return Vec::new();
                    }

                    valid = true;
                }
                c @ (b'-' | b':') => {
                    if pipes == 0 && !columns.is_empty() {
                        // Need a pipe after the first column (first column
                        // doesn't need to start with one)
                        return Vec::new();
                    }

                    let mut left = false;
                    let mut right = false;
                    if c == b':' {
                        left = true;
                        valid = true;
                        i += 1;
                    }

                    let dashes = strspn(line, b"-", i);
                    if dashes == 0 {
                        // Need at least one dash
                        return Vec::new();
                    }

                    i += dashes;

                    if line.get(i) == Some(&b':') {
                        right = true;
                        valid = true;
                        i += 1;
                    }

                    columns.push(Self::get_alignment(left, right));
                    // Next, need another pipe
                    pipes = 0;
                }
                b' ' | b'\t' => {
                    // White space is allowed between pipes and columns
                    i += strspn(line, b" \t", i);
                }
                _ => {
                    // Any other character is invalid
                    return Vec::new();
                }
            }
        }

        if !valid {
            return Vec::new();
        }

        columns
    }

    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "PHP's TableStartParser::getAlignment($left, $right)"
    )]
    const fn get_alignment(left: bool, right: bool) -> Option<&'static str> {
        match (left, right) {
            (true, true) => Some(ALIGN_CENTER),
            (true, false) => Some(ALIGN_LEFT),
            (false, true) => Some(ALIGN_RIGHT),
            (false, false) => None,
        }
    }
}

/// `strspn($subject, $mask, $offset)`.
fn strspn(subject: &[u8], mask: &[u8], offset: usize) -> usize {
    subject
        .get(offset..)
        .unwrap_or_default()
        .iter()
        .take_while(|byte| mask.contains(byte))
        .count()
}

impl Aware for TableStartParser {}

impl BlockStartParserInterface for TableStartParser {
    fn try_start(
        &self,
        cursor: &mut Cursor,
        parser_state: &MarkdownParserState,
    ) -> Result<Option<BlockStart>> {
        if cursor.is_indented() {
            return Ok(BlockStart::none());
        }

        let Some(paragraph) = parser_state.get_paragraph_content() else {
            return Ok(BlockStart::none());
        };

        // Check the (short) current line for a delimiter row before touching
        // the paragraph content.
        let columns = Self::parse_separator(cursor);
        if columns.is_empty() {
            return Ok(BlockStart::none());
        }

        let last_line_break = paragraph.rfind('\n');
        let last_line = last_line_break.map_or(paragraph.as_str(), |at| &paragraph[at + 1..]);

        // Per the GFM spec, the header row must have the same number of cells
        // as the delimiter row
        let header_cells = TableParser::split(last_line);
        if header_cells.len() != columns.len() {
            return Ok(BlockStart::none());
        }

        cursor.advance_to_end();

        let mut parsers: Vec<SharedBlockContinueParser> = Vec::new();
        let line_offsets = if let Some(at) = last_line_break {
            let mut p = ParagraphParser::new();
            p.add_line(&paragraph[..at])?;
            parsers.push(shared(p));

            // The paragraph keeps its start, but the table only takes over its
            // last line
            vec![None, Some(1)]
        } else {
            Vec::new()
        };

        parsers.push(shared(TableParser::new(
            columns,
            header_cells,
            self.max_autocompleted_cells,
        )));

        Ok(Some(
            BlockStart::of(parsers)
                .at(cursor)
                .replace_active_block_parser()
                .with_line_offsets(line_offsets),
        ))
    }
}
