//! `InlineParserEngine`: runs the inline parsers over a block's text.
//!
//! Upstream: league/commonmark src/Parser/InlineParserEngine.php src/Parser/InlineParserEngineInterface.php

use std::collections::BTreeMap;

use php_value::ops;

use super::inline::SharedInlineParser;
use super::{Cursor, InlineParserContext};
use crate::delimiter::StackBottom;
use crate::environment::EnvironmentRef;
use crate::exception::Result;
use crate::node::inline::Text;
use crate::node::{Node, adjacent_text_merger};
use crate::reference::SharedReferenceMap;
use crate::util::preg;

/// `InlineParserEngine`.
#[derive(Debug)]
pub struct InlineParserEngine {
    environment: EnvironmentRef,
    reference_map: SharedReferenceMap,
    /// Each parser, its regex, and whether the regex is multibyte.
    parsers: Vec<(SharedInlineParser, String, bool)>,
    slot_count: i64,
}

impl InlineParserEngine {
    /// `new InlineParserEngine($environment, $referenceMap)`.
    ///
    /// # Errors
    ///
    /// When an extension fails to register.
    pub fn new(environment: EnvironmentRef, reference_map: SharedReferenceMap) -> Result<Self> {
        let mut parsers = Vec::new();
        for parser in environment.get_inline_parsers()? {
            let regex = parser.get_match_definition().get_regex();
            let multibyte = regex.len() != regex.chars().count();
            parsers.push((parser, regex, multibyte));
        }
        let slot_count = i64::try_from(parsers.len() * 2).unwrap_or(i64::MAX).max(1);
        Ok(Self {
            environment,
            reference_map,
            parsers,
            slot_count,
        })
    }

    /// `parse($contents, $block)`.
    ///
    /// # Errors
    ///
    /// When a parser or a delimiter processor fails.
    pub fn parse(&self, contents: &str, block: &Node) -> Result<()> {
        let contents = contents.trim_matches([' ', '\t', '\n', '\r', '\0', '\u{b}']);
        let cursor = Cursor::new(contents);
        let max = ops::to_int(
            &self
                .environment
                .get_configuration()
                .get("max_delimiters_per_line")?,
        );
        let mut context =
            InlineParserContext::new(cursor, block.clone(), self.reference_map.clone(), max);

        // Have all parsers look at the line to determine what they might
        // want to parse and what positions they exist at
        let mut last_position = -1;
        let mut parsed = true;
        for (key, sets) in self.match_parsers(contents) {
            let match_position = key.div_euclid(self.slot_count);
            if match_position != last_position {
                if !parsed {
                    // Despite potentially being interested, nothing actually
                    // parsed text at the previous position, so add that
                    // character and continue onwards
                    let character = context
                        .get_cursor()
                        .get_current_character()
                        .unwrap_or("")
                        .to_owned();
                    Self::add_plain_text(&character, block)?;
                    context.get_cursor().advance();
                }

                last_position = match_position;
                let current_position = context.get_cursor().get_position();
                // We've already gone past this point
                if current_position > match_position {
                    parsed = true;
                    continue;
                }

                // We've skipped over some uninteresting text that should be
                // added as a plain text node
                if current_position < match_position {
                    let cursor = context.get_cursor();
                    cursor.advance_by(match_position - current_position, false);
                    let previous = cursor.get_previous_text().to_owned();
                    Self::add_plain_text(&previous, block)?;
                }

                parsed = false;
            } else if parsed {
                // A parser has successfully handled the text at this
                // position; don't consider any others here
                continue;
            }

            // We're now at a potential start - see if this parser can handle
            // it
            let index = usize::try_from(key.rem_euclid(self.slot_count) >> 1).unwrap_or(0);
            let parser = self.parsers[index].0.clone();
            for set in sets {
                context.set_matches(set);
                parsed = parser.parse(&mut context)?;
                if parsed {
                    break;
                }
            }
        }

        if !parsed {
            let character = context
                .get_cursor()
                .get_current_character()
                .unwrap_or("")
                .to_owned();
            Self::add_plain_text(&character, block)?;
            context.get_cursor().advance();
        }

        // Add any remaining text that wasn't parsed
        if !context.get_cursor().is_at_end() {
            let remainder = context.get_cursor().get_remainder();
            Self::add_plain_text(&remainder, block)?;
        }

        // Process any delimiters that were found
        let processors = self.environment.get_delimiter_processors()?;
        let delimiter_stack = context.get_delimiter_stack();
        delimiter_stack.process_delimiters(StackBottom::Delimiter(None), &processors)?;
        delimiter_stack.remove_all(StackBottom::Delimiter(None));

        // Combine adjacent text notes into one
        adjacent_text_merger::merge_child_nodes(block);
        Ok(())
    }

    fn add_plain_text(text: &str, container: &Node) -> Result<()> {
        if let Some(last_inline) = container.last_child()
            && !last_inline.data().has("delim").unwrap_or(false)
            && let Some(mut last) = last_inline.downcast_mut::<Text>()
        {
            last.append(text);
            return Ok(());
        }
        container.append_child(&Text::node(text))
    }

    /// The matches of every parser, keyed by `position * slotCount +
    /// slot` and sorted; each is a list of match sets (the full match
    /// and the groups).
    fn match_parsers(&self, contents: &str) -> BTreeMap<i64, Vec<Vec<String>>> {
        let is_multibyte = !contents.is_ascii();
        let mut ret: BTreeMap<i64, Vec<Vec<String>>> = BTreeMap::new();

        for (parser_index, (_, regex, is_regex_multibyte)) in self.parsers.iter().enumerate() {
            let mut regex = regex.clone();
            if is_multibyte || *is_regex_multibyte {
                regex.push('u');
            }
            let slot = i64::try_from(parser_index * 2).unwrap_or(i64::MAX);
            // The regex failed part-way through the line (or did not
            // compile), so ignore this parser entirely
            let Ok(all) = preg::match_all(&regex, contents) else {
                continue;
            };
            let mut last_byte_offset = 0;
            let mut last_char_offset = 0;
            let mut last_key = -1;
            for groups in all {
                let Some((start, _)) = groups.first().copied().flatten() else {
                    continue;
                };
                let offset = if is_multibyte {
                    last_char_offset += contents
                        .get(last_byte_offset..start)
                        .map_or(0, |s| s.chars().count());
                    last_byte_offset = start;
                    last_char_offset
                } else {
                    start
                };
                let mut key = i64::try_from(offset).unwrap_or(i64::MAX) * self.slot_count + slot;
                if key == last_key {
                    key += 1;
                }
                last_key = key;

                // Trailing groups that did not take part are left out, as
                // PCRE leaves them out; others are ''.
                let used = groups
                    .iter()
                    .rposition(Option::is_some)
                    .map_or(0, |i| i + 1);
                let set: Vec<String> = groups[..used]
                    .iter()
                    .map(|g| {
                        g.and_then(|(s, e)| contents.get(s..e))
                            .unwrap_or("")
                            .to_owned()
                    })
                    .collect();
                ret.insert(key, vec![set]);
            }
        }

        ret
    }
}
