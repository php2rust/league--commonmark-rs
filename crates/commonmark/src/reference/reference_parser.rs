//! `ReferenceParser`: link reference definitions at the start of a
//! paragraph, fed one line at a time.
//!
//! Upstream: league/commonmark src/Reference/ReferenceParser.php

use super::Reference;
use crate::exception::Result;
use crate::parser::cursor::Cursor;
use crate::util::{link_parser_helper, mb};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    /// Looking for the start of a definition, i.e. `[`
    StartDefinition,
    /// Looking for and parsing the label, i.e. `[foo]` within `[foo]`
    Label,
    /// Parsing the destination, i.e. `/url` in `[foo]: /url`
    Destination,
    /// Looking for the start of a title, i.e. the first `"` in
    /// `[foo]: /url "title"`
    StartTitle,
    /// Parsing the content of the title, i.e. `title` in
    /// `[foo]: /url "title"`
    Title,
    /// End state, no matter what kind of lines we add, they won't be
    /// references
    Paragraph,
}

/// `ReferenceParser`.
#[derive(Debug, Clone)]
pub struct ReferenceParser {
    paragraph: String,
    references: Vec<Reference>,
    state: State,
    label: Option<String>,
    destination: Option<String>,
    title: String,
    title_delimiter: Option<String>,
    reference_valid: bool,
}

impl Default for ReferenceParser {
    fn default() -> Self {
        Self {
            paragraph: String::new(),
            references: Vec::new(),
            state: State::StartDefinition,
            label: None,
            destination: None,
            title: String::new(),
            title_delimiter: None,
            reference_valid: false,
        }
    }
}

impl ReferenceParser {
    /// `getParagraphContent()`: the lines that are not definitions.
    pub fn get_paragraph_content(&self) -> &str {
        &self.paragraph
    }

    /// `getReferences()`.
    pub fn get_references(&mut self) -> Vec<Reference> {
        if self.reference_valid && self.state == State::Title {
            // The title was never closed, so the definition has no title
            self.title.clear();
        }

        self.finish_reference();

        self.references.clone()
    }

    /// `hasReferences()`.
    pub const fn has_references(&self) -> bool {
        !self.references.is_empty()
    }

    /// `parse($line)`.
    ///
    /// # Errors
    ///
    /// A regular expression this port cannot run.
    pub fn parse(&mut self, line: &str) -> Result<()> {
        if !self.paragraph.is_empty() {
            self.paragraph.push('\n');
        }

        self.paragraph.push_str(line);

        if line.is_empty() {
            return Ok(());
        }

        // Definitions can only precede paragraph text and must start with '['
        // after indentation. Lines continuing a definition still need the
        // cursor, regardless of their first character.
        if self.state == State::Paragraph
            || (self.state == State::StartDefinition
                && !line.trim_start_matches([' ', '\t']).starts_with('['))
        {
            self.state = State::Paragraph;

            return Ok(());
        }

        let mut cursor = Cursor::new(line);
        while !cursor.is_at_end() {
            let result = match self.state {
                State::Paragraph => return Ok(()),
                State::StartDefinition => self.parse_start_definition(&mut cursor),
                State::Label => self.parse_label(&mut cursor)?,
                State::Destination => self.parse_destination(&mut cursor)?,
                State::StartTitle => self.parse_start_title(&mut cursor),
                State::Title => self.parse_title(&mut cursor)?,
            };

            if !result {
                self.state = State::Paragraph;

                return Ok(());
            }
        }
        Ok(())
    }

    fn parse_start_definition(&mut self, cursor: &mut Cursor) -> bool {
        cursor.advance_to_next_non_space_or_tab();
        if cursor.is_at_end() || cursor.get_current_character() != Some("[") {
            return false;
        }

        self.state = State::Label;
        self.label = Some(String::new());

        cursor.advance();
        if cursor.is_at_end()
            && let Some(label) = &mut self.label
        {
            label.push('\n');
        }

        true
    }

    fn parse_label(&mut self, cursor: &mut Cursor) -> Result<bool> {
        cursor.advance_to_next_non_space_or_tab();

        let Some(partial_label) = link_parser_helper::parse_partial_link_label(cursor)? else {
            return Ok(false);
        };

        let label = self.label.get_or_insert_with(String::new);
        label.push_str(&partial_label);

        if cursor.is_at_end() {
            // label might continue on next line
            label.push('\n');

            return Ok(true);
        }

        if cursor.get_current_character() != Some("]") {
            return Ok(false);
        }

        cursor.advance();

        // end of label
        if cursor.get_current_character() != Some(":") {
            return Ok(false);
        }

        cursor.advance();

        // spec: A link label can have at most 999 characters inside the
        // square brackets
        if mb::strlen(label) > 999 {
            return Ok(false);
        }

        // spec: A link label must contain at least one non-whitespace
        // character
        if mb::trim(label).is_empty() {
            return Ok(false);
        }

        cursor.advance_to_next_non_space_or_tab();

        self.state = State::Destination;

        Ok(true)
    }

    fn parse_destination(&mut self, cursor: &mut Cursor) -> Result<bool> {
        cursor.advance_to_next_non_space_or_tab();

        let Some(destination) = link_parser_helper::parse_link_destination(cursor)? else {
            return Ok(false);
        };

        self.destination = Some(destination);

        let advanced = cursor.advance_to_next_non_space_or_tab();
        if cursor.is_at_end() {
            // Destination was at end of line, so this is a valid reference for
            // sure (and maybe a title). If not at end of line, wait for title to
            // be valid first.
            self.reference_valid = true;
            self.paragraph.clear();
        } else if advanced == 0 {
            // spec: The title must be separated from the link destination by
            // whitespace
            return Ok(false);
        } else if !matches!(cursor.get_current_character(), Some("\"" | "'" | "(")) {
            // Other text after the destination on the same line, so this is not
            // a link reference definition (and not the start of another one
            // either)
            return Ok(false);
        }

        self.state = State::StartTitle;

        Ok(true)
    }

    fn parse_start_title(&mut self, cursor: &mut Cursor) -> bool {
        cursor.advance_to_next_non_space_or_tab();
        if cursor.is_at_end() {
            self.state = State::StartDefinition;

            return true;
        }

        self.title_delimiter = match cursor.get_current_character() {
            Some(c @ ("\"" | "'")) => Some(c.to_owned()),
            Some("(") => Some(")".to_owned()),
            // no title delimter found
            _ => None,
        };

        if self.title_delimiter.is_some() {
            self.state = State::Title;
            cursor.advance();
            if cursor.is_at_end() {
                self.title.push('\n');
            }
        } else {
            self.finish_reference();
            // There might be another reference instead, try that for the same
            // character.
            self.state = State::StartDefinition;
        }

        true
    }

    fn parse_title(&mut self, cursor: &mut Cursor) -> Result<bool> {
        let delimiter = self.title_delimiter.clone().unwrap_or_default();
        let Some(mut title) = link_parser_helper::parse_partial_link_title(cursor, &delimiter)?
        else {
            // Invalid title, stop. The title collected so far must not be used.
            self.title.clear();

            return Ok(false);
        };

        // Did we find the end delimiter? The source must be checked, as the
        // title can end with an escaped delimiter or an entity.
        let end_delimiter_found = ends_with_unescaped(cursor.get_previous_text(), &delimiter);
        if end_delimiter_found {
            // Chop it off
            title.truncate(title.len() - delimiter.len());
        }

        self.title.push_str(&title);

        if !end_delimiter_found && cursor.is_at_end() {
            // Title still going, continue on next line
            self.title.push('\n');

            return Ok(true);
        }

        // We either hit the end delimiter or some extra whitespace
        cursor.advance_to_next_non_space_or_tab();
        if !cursor.is_at_end() {
            // spec: No further non-whitespace characters may occur on the line.
            // The title collected so far must not be used.
            self.title.clear();

            return Ok(false);
        }

        self.reference_valid = true;
        self.finish_reference();
        self.paragraph.clear();

        // See if there's another definition
        self.state = State::StartDefinition;

        Ok(true)
    }

    fn finish_reference(&mut self) {
        if !self.reference_valid {
            return;
        }

        self.references.push(Reference::new(
            self.label.as_deref().unwrap_or(""),
            self.destination.as_deref().unwrap_or(""),
            &self.title,
        ));

        self.label = None;
        self.reference_valid = false;
        self.destination = None;
        self.title.clear();
        self.title_delimiter = None;
    }
}

/// Whether `text` ends with `delimiter` after an even number of backslashes.
fn ends_with_unescaped(text: &str, delimiter: &str) -> bool {
    !delimiter.is_empty()
        && text.strip_suffix(delimiter).is_some_and(|before| {
            (before.len() - before.trim_end_matches('\\').len()).is_multiple_of(2)
        })
}
