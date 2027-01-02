//! Emphasis-like delimiter runs and link brackets found while parsing
//! inlines, and the stack that pairs them.
//!
//! The stack keeps its delimiters and brackets in arenas and links them by
//! index, as upstream links its objects by reference: a [`DelimiterId`]
//! and a [`BracketId`] stand for the objects.
//!
//! Upstream: league/commonmark src/Delimiter/Bracket.php src/Delimiter/Delimiter.php src/Delimiter/DelimiterInterface.php src/Delimiter/DelimiterStack.php

pub mod delimiter_parser;
pub mod processor;

use std::collections::HashMap;

pub use self::processor::{DelimiterProcessorCollection, DelimiterProcessorInterface};
use crate::exception::Result;
use crate::node::{Node, adjacent_text_merger};

/// A delimiter of a [`DelimiterStack`].
pub type DelimiterId = usize;
/// A bracket of a [`DelimiterStack`].
pub type BracketId = usize;

/// `Delimiter`: a run of delimiter characters.
#[derive(Debug, Clone)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "the fields of PHP's Delimiter"
)]
pub struct Delimiter {
    char: String,
    length: i64,
    original_length: i64,
    inline_node: Node,
    previous: Option<DelimiterId>,
    next: Option<DelimiterId>,
    can_open: bool,
    can_close: bool,
    active: bool,
    index: Option<i64>,
}

impl Delimiter {
    /// `new Delimiter($char, $numDelims, $node, $canOpen, $canClose,
    /// $index)`.
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "the parameters of PHP's Delimiter constructor"
    )]
    pub fn new(
        char: impl Into<String>,
        num_delims: i64,
        node: Node,
        can_open: bool,
        can_close: bool,
        index: Option<i64>,
    ) -> Self {
        Self {
            char: char.into(),
            length: num_delims,
            original_length: num_delims,
            inline_node: node,
            previous: None,
            next: None,
            can_open,
            can_close,
            active: true,
            index,
        }
    }

    /// `canClose()`.
    pub const fn can_close(&self) -> bool {
        self.can_close
    }

    /// `canOpen()`.
    pub const fn can_open(&self) -> bool {
        self.can_open
    }

    /// `isActive()`.
    pub const fn is_active(&self) -> bool {
        self.active
    }

    /// `setActive($active)`.
    pub const fn set_active(&mut self, active: bool) {
        self.active = active;
    }

    /// `getChar()`.
    pub fn get_char(&self) -> &str {
        &self.char
    }

    /// `getIndex()`.
    pub const fn get_index(&self) -> Option<i64> {
        self.index
    }

    /// `getNext()`.
    pub const fn get_next(&self) -> Option<DelimiterId> {
        self.next
    }

    /// `getPrevious()`.
    pub const fn get_previous(&self) -> Option<DelimiterId> {
        self.previous
    }

    /// `setNext($next)`.
    pub const fn set_next(&mut self, next: Option<DelimiterId>) {
        self.next = next;
    }

    /// `setPrevious($previous)`.
    pub const fn set_previous(&mut self, previous: Option<DelimiterId>) {
        self.previous = previous;
    }

    /// `getLength()`.
    pub const fn get_length(&self) -> i64 {
        self.length
    }

    /// `setLength($length)`.
    pub const fn set_length(&mut self, length: i64) {
        self.length = length;
    }

    /// `getOriginalLength()`.
    pub const fn get_original_length(&self) -> i64 {
        self.original_length
    }

    /// `getInlineNode()`.
    pub const fn get_inline_node(&self) -> &Node {
        &self.inline_node
    }
}

/// `Bracket`: a `[` or `![` that may open a link or image.
#[derive(Debug, Clone)]
#[expect(clippy::struct_excessive_bools, reason = "the fields of PHP's Bracket")]
pub struct Bracket {
    node: Node,
    previous: Option<BracketId>,
    has_next: bool,
    position: i64,
    image: bool,
    active: bool,
}

impl Bracket {
    /// `getNode()`.
    pub const fn get_node(&self) -> &Node {
        &self.node
    }

    /// `getPrevious()`.
    pub const fn get_previous(&self) -> Option<BracketId> {
        self.previous
    }

    /// `hasNext()`.
    pub const fn has_next(&self) -> bool {
        self.has_next
    }

    /// `getPosition()`.
    pub const fn get_position(&self) -> i64 {
        self.position
    }

    /// `isImage()`.
    pub const fn is_image(&self) -> bool {
        self.image
    }

    /// `isActive()`.
    pub const fn is_active(&self) -> bool {
        self.active
    }
}

/// The bottom of the stack for `processDelimiters()` and `removeAll()`: a
/// position, or a delimiter (`null` is `Position(-1)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StackBottom {
    /// A position in the line.
    Position(i64),
    /// A delimiter of the stack.
    Delimiter(Option<DelimiterId>),
}

/// `DelimiterStack`.
#[derive(Debug, Clone)]
pub struct DelimiterStack {
    delimiters: Vec<Delimiter>,
    top: Option<DelimiterId>,
    brackets_arena: Vec<Bracket>,
    brackets: Option<BracketId>,
    missing_index_cache: HashMap<DelimiterId, i64>,
    match_position: i64,
    remaining_delimiters: i64,
}

impl Default for DelimiterStack {
    fn default() -> Self {
        Self::new(i64::MAX)
    }
}

impl DelimiterStack {
    /// `new DelimiterStack($maximumStackSize)`.
    pub fn new(maximum_stack_size: i64) -> Self {
        Self {
            delimiters: Vec::new(),
            top: None,
            brackets_arena: Vec::new(),
            brackets: None,
            missing_index_cache: HashMap::new(),
            match_position: -1,
            remaining_delimiters: maximum_stack_size,
        }
    }

    /// The delimiter `id`.
    pub fn delimiter(&self, id: DelimiterId) -> &Delimiter {
        &self.delimiters[id]
    }

    /// The delimiter `id`, to change it.
    pub fn delimiter_mut(&mut self, id: DelimiterId) -> &mut Delimiter {
        &mut self.delimiters[id]
    }

    /// The bracket `id`.
    pub fn bracket(&self, id: BracketId) -> &Bracket {
        &self.brackets_arena[id]
    }

    /// The top of the stack.
    pub const fn top(&self) -> Option<DelimiterId> {
        self.top
    }

    /// `push($newDelimiter)`.
    pub fn push(&mut self, mut new_delimiter: Delimiter) {
        // Charge the whole run, not just one per run: a single long run can
        // produce deeply-nested emphasis
        let cost = new_delimiter.get_length().max(1);
        if cost > self.remaining_delimiters {
            // Once the limit is hit, ignore all subsequent delimiters (even
            // shorter ones)
            self.remaining_delimiters = 0;
            return;
        }
        self.remaining_delimiters -= cost;
        let id = self.delimiters.len();
        // Remove this in 3.0, when every delimiter must have an index and
        // there's nothing left to work out
        if new_delimiter.index.is_none() {
            // Keep these in order, even if they come from the same match
            let bracket_position = self.get_last_bracket().map_or(-1, Bracket::get_position);
            let index = self
                .get_index(self.top)
                .max(bracket_position)
                .max(self.match_position)
                + 1;
            self.missing_index_cache.insert(id, index);
        }

        new_delimiter.previous = self.top;
        self.delimiters.push(new_delimiter);
        if let Some(top) = self.top {
            self.delimiters[top].next = Some(id);
        }
        self.top = Some(id);
    }

    /// `setMatchPosition($position)`: where the text being parsed starts,
    /// which is used for delimiters that are added without an index
    /// (deprecated upstream).
    pub const fn set_match_position(&mut self, position: i64) {
        self.match_position = position;
    }

    /// `addBracket($node, $index, $image)`.
    pub fn add_bracket(&mut self, node: Node, index: i64, image: bool) {
        if let Some(last) = self.brackets {
            self.brackets_arena[last].has_next = true;
        }
        let id = self.brackets_arena.len();
        self.brackets_arena.push(Bracket {
            node,
            previous: self.brackets,
            has_next: false,
            position: index,
            image,
            active: true,
        });
        self.brackets = Some(id);
    }

    /// `getLastBracket()`.
    pub fn get_last_bracket(&self) -> Option<&Bracket> {
        self.brackets.map(|id| &self.brackets_arena[id])
    }

    /// `findEarliest($stackBottom)` (private in PHP; upstream's tests
    /// call it).
    pub fn find_earliest(&self, stack_bottom: i64) -> Option<DelimiterId> {
        // Move back to first relevant delim.
        let mut delimiter = self.top;
        let mut last_checked = None;
        while let Some(d) = delimiter
            && self.get_index(Some(d)) > stack_bottom
        {
            last_checked = Some(d);
            delimiter = self.delimiters[d].previous;
        }
        last_checked
    }

    /// `removeBracket()`.
    pub fn remove_bracket(&mut self) {
        let Some(last) = self.brackets else {
            return;
        };
        self.brackets = self.brackets_arena[last].previous;
        if let Some(previous) = self.brackets {
            self.brackets_arena[previous].has_next = false;
        }
    }

    /// `removeDelimiter($delimiter)`.
    pub fn remove_delimiter(&mut self, delimiter: DelimiterId) {
        let previous = self.delimiters[delimiter].previous;
        let next = self.delimiters[delimiter].next;
        if let Some(previous) = previous {
            self.delimiters[previous].next = next;
        }
        match next {
            // top of stack
            None => self.top = previous,
            Some(next) => self.delimiters[next].previous = previous,
        }
        self.delimiters[delimiter].previous = None;
        self.delimiters[delimiter].next = None;
        self.missing_index_cache.remove(&delimiter);
    }

    fn remove_delimiter_and_node(&mut self, delimiter: DelimiterId) {
        self.delimiters[delimiter].inline_node.detach();
        self.remove_delimiter(delimiter);
    }

    /// `nearestOpenerOnStack($openers)`: the last of the given openers that
    /// is still on the stack; the ones after it are dropped.
    fn nearest_opener_on_stack(&self, openers: &mut Vec<DelimiterId>) -> Option<DelimiterId> {
        while let Some(&opener) = openers.last() {
            // remove_delimiter() clears both links, and a delimiter still on
            // the stack without either is the top
            let delimiter = &self.delimiters[opener];
            if delimiter.previous.is_some() || delimiter.next.is_some() || self.top == Some(opener)
            {
                return Some(opener);
            }
            openers.pop();
        }
        None
    }

    /// `removeDelimitersBetween($opener, $closer)` (private in PHP;
    /// upstream's tests call it).
    pub fn remove_delimiters_between(&mut self, opener: DelimiterId, closer: DelimiterId) {
        let mut delimiter = self.delimiters[closer].previous;
        let opener_position = self.get_index(Some(opener));
        while let Some(d) = delimiter
            && self.get_index(Some(d)) > opener_position
        {
            let previous = self.delimiters[d].previous;
            self.remove_delimiter(d);
            delimiter = previous;
        }
    }

    fn bottom_position(&self, stack_bottom: StackBottom) -> i64 {
        match stack_bottom {
            StackBottom::Position(position) => position,
            StackBottom::Delimiter(delimiter) => self.get_index(delimiter),
        }
    }

    /// `removeAll($stackBottom)`.
    pub fn remove_all(&mut self, stack_bottom: StackBottom) {
        let stack_bottom_position = self.bottom_position(stack_bottom);
        while let Some(top) = self.top
            && self.get_index(Some(top)) > stack_bottom_position
        {
            self.remove_delimiter(top);
        }
    }

    /// `removeEarlierMatches($character)`.
    pub fn remove_earlier_matches(&mut self, character: &str) {
        let mut opener = self.top;
        while let Some(o) = opener {
            if self.delimiters[o].char == character {
                self.delimiters[o].active = false;
            }
            opener = self.delimiters[o].previous;
        }
    }

    /// `deactivateLinkOpeners()`.
    pub fn deactivate_link_openers(&mut self) {
        let mut opener = self.brackets;
        while let Some(o) = opener
            && self.brackets_arena[o].active
        {
            self.brackets_arena[o].active = false;
            opener = self.brackets_arena[o].previous;
        }
    }

    /// `searchByCharacter($characters)`.
    pub fn search_by_character(&self, characters: &[&str]) -> Option<DelimiterId> {
        let mut opener = self.top;
        while let Some(o) = opener {
            if characters.contains(&self.delimiters[o].char.as_str()) {
                break;
            }
            opener = self.delimiters[o].previous;
        }
        opener
    }

    /// The search of `processDelimiters()` for the opener of `closer`, from
    /// `nearest` down to `lowest_position`: the opener with the number of
    /// delimiters to use, and whether there was a potential opener.
    fn find_opener(
        &self,
        nearest: Option<DelimiterId>,
        closer: DelimiterId,
        lowest_position: i64,
        delimiter_processor: &dyn DelimiterProcessorInterface,
    ) -> Result<(Option<(DelimiterId, i64)>, bool)> {
        let opening_delimiter_char = delimiter_processor.get_opening_character();
        let mut potential_opener_found = false;
        let mut opener = nearest;
        while let Some(o) = opener
            && self.get_index(Some(o)) >= lowest_position
        {
            let delimiter = &self.delimiters[o];
            if delimiter.can_open && delimiter.char == opening_delimiter_char {
                potential_opener_found = true;
                let use_delims =
                    delimiter_processor.get_delimiter_use(delimiter, &self.delimiters[closer])?;
                if use_delims > 0 {
                    return Ok((Some((o, use_delims)), true));
                }
            }
            opener = delimiter.previous;
        }
        Ok((None, potential_opener_found))
    }

    /// `processDelimiters($stackBottom, $processors)`.
    ///
    /// # Errors
    ///
    /// When a delimiter processor fails.
    pub fn process_delimiters(
        &mut self,
        stack_bottom: StackBottom,
        processors: &DelimiterProcessorCollection,
    ) -> Result<()> {
        let mut openers_bottom: HashMap<String, i64> = HashMap::new();
        // Potential openers for processors that never move the nodes between
        // a pair, by character
        let mut non_wrapping_openers: HashMap<String, Vec<DelimiterId>> = HashMap::new();
        let stack_bottom_position = self.bottom_position(stack_bottom);

        // Find first closer above stackBottom
        let mut closer = self.find_earliest(stack_bottom_position);

        // Move forward, looking for closers, and handling each
        while let Some(c) = closer {
            let closing_delimiter_char = self.delimiters[c].char.clone();
            let delimiter_processor = processors.get_delimiter_processor(&closing_delimiter_char);
            let Some(delimiter_processor) = delimiter_processor else {
                closer = self.delimiters[c].next;
                continue;
            };
            let non_wrapping = delimiter_processor.is_non_wrapping();
            if !self.delimiters[c].can_close {
                if non_wrapping && self.delimiters[c].can_open {
                    non_wrapping_openers
                        .entry(closing_delimiter_char)
                        .or_default()
                        .push(c);
                }
                closer = self.delimiters[c].next;
                continue;
            }

            let cache_key = delimiter_processor.get_cache_key(&self.delimiters[c]);
            let cacheable = cache_key.is_some();
            let openers_bottom_cache_key =
                cache_key.unwrap_or_else(|| closing_delimiter_char.clone());

            let opening_delimiter_char = delimiter_processor.get_opening_character();
            let nearest = if non_wrapping {
                // Pairs of these leave the delimiters between them on the
                // stack, so start from the nearest opener of this kind instead
                // of walking back over those delimiters for every closer
                non_wrapping_openers
                    .get_mut(&opening_delimiter_char)
                    .and_then(|openers| self.nearest_opener_on_stack(openers))
            } else {
                self.delimiters[c].previous
            };
            let lowest_position = openers_bottom
                .get(&openers_bottom_cache_key)
                .copied()
                .unwrap_or(0)
                .max(stack_bottom_position + 1);
            let (opener, potential_opener_found) =
                self.find_opener(nearest, c, lowest_position, &*delimiter_processor)?;

            let Some((o, use_delims)) = opener else {
                // Set lower bound for future searches
                if !potential_opener_found || cacheable {
                    let index = self.get_index(Some(c));
                    openers_bottom.insert(openers_bottom_cache_key, index);
                }

                if !potential_opener_found && !self.delimiters[c].can_open {
                    // We can remove a closer that can't be an opener,
                    // once we've seen there's no matching opener.
                    let next = self.delimiters[c].next;
                    self.remove_delimiter(c);
                    closer = next;
                } else {
                    if non_wrapping && self.delimiters[c].can_open {
                        non_wrapping_openers
                            .entry(closing_delimiter_char)
                            .or_default()
                            .push(c);
                    }
                    closer = self.delimiters[c].next;
                }

                continue;
            };

            let opener_node = self.delimiters[o].inline_node.clone();
            let closer_node = self.delimiters[c].inline_node.clone();

            // Remove number of used delimiters from stack and inline nodes.
            self.delimiters[o].length -= use_delims;
            self.delimiters[c].length -= use_delims;

            for node in [&opener_node, &closer_node] {
                let literal = node.literal().unwrap_or_default();
                let keep = usize::try_from(i64::try_from(literal.len()).unwrap_or(0) - use_delims)
                    .unwrap_or(0);
                node.set_literal(literal.get(..keep).unwrap_or_default());
            }

            // A processor that never moves the nodes between opener and closer
            // leaves the delimiters between them on the stack, so they can
            // still pair with delimiters outside (as in commonmark.js and
            // cmark)
            if !non_wrapping {
                self.remove_delimiters_between(o, c);
                // The delimiter processor can re-parent the nodes between
                // opener and closer, so make sure they're contiguous already.
                // Exclusive because we want to keep opener/closer themselves.
                adjacent_text_merger::merge_text_nodes_between_exclusive(
                    &opener_node,
                    &closer_node,
                );
            }
            delimiter_processor.process(&opener_node, &closer_node, use_delims)?;

            // No delimiter characters left to process, so we can remove
            // delimiter and the now empty node.
            if self.delimiters[o].length == 0 {
                self.remove_delimiter_and_node(o);
            }

            if self.delimiters[c].length == 0 {
                let next = self.delimiters[c].next;
                self.remove_delimiter_and_node(c);
                closer = next;
            }
        }

        // Remove all delimiters
        self.remove_all(StackBottom::Position(stack_bottom_position));
        Ok(())
    }

    /// `getIndex($delimiter)` (private in PHP; upstream's tests call it).
    pub fn get_index(&self, delimiter: Option<DelimiterId>) -> i64 {
        let Some(delimiter) = delimiter else {
            return -1;
        };
        if let Some(index) = self.delimiters[delimiter].index {
            return index;
        }
        if let Some(&index) = self.missing_index_cache.get(&delimiter) {
            return index;
        }
        // This delimiter isn't on the stack, either because it was removed or
        // because it was never pushed
        self.get_index(self.delimiters[delimiter].previous) + 1
    }
}
