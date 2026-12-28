//! `LinkParserHelper`: link destinations, labels and titles.
//!
//! Upstream: league/commonmark src/Util/LinkParserHelper.php

use php2rs_compatibility_tools::regex;

use super::{mb, preg, regex_helper, url_encoder};
use crate::exception::Result;
use crate::parser::cursor::Cursor;

/// `parseLinkDestination($cursor)`: the destination, unescaped and
/// encoded, or `None` when there is none.
pub fn parse_link_destination(cursor: &mut Cursor) -> Result<Option<String>> {
    if cursor.get_current_character() == Some("<") {
        return parse_destination_braces(cursor);
    }

    let Some(destination) = manually_parse_link_destination(cursor) else {
        return Ok(None);
    };

    Ok(Some(url_encoder::unescape_and_encode(
        &regex_helper::unescape(&destination)?,
    )))
}

/// `parseLinkLabel($cursor)`: the length of the label `[...]` at the
/// cursor, 0 when there is none.
pub fn parse_link_label(cursor: &mut Cursor) -> Result<i64> {
    if cursor.get_current_character() != Some("[") {
        return Ok(0);
    }

    let state = cursor.save_state();
    // {0,999} bounds runs of escapes. Upstream starts this with
    // `(*NO_START_OPT)`, for an optimization of PCRE's which php2rust-regex
    // does not have.
    let Some(matched) = cursor.match_in_place(r"/\G\[(?:[^\\\[\]]++|\\.){0,999}+\]/s")? else {
        return Ok(0);
    };

    let length = mb::strlen(&matched);

    if length > 1001 {
        cursor.restore_state(state);

        return Ok(0);
    }

    Ok(length)
}

/// `parsePartialLinkLabel($cursor)`.
pub fn parse_partial_link_label(cursor: &mut Cursor) -> Result<Option<String>> {
    cursor.match_in_place(r"/\G(?:[^\\\[\]]++|\\.?)*+/")
}

/// `parseLinkTitle($cursor)`: the title without its quotes, unescaped.
pub fn parse_link_title(cursor: &mut Cursor) -> Result<Option<String>> {
    let regex = format!("/\\G{}/", regex_helper::PARTIAL_LINK_TITLE_UNANCHORED);
    if let Some(title) = cursor.match_in_place(&regex)?
        && !title.is_empty()
        && title != "0"
    {
        // Chop off quotes from title and unescape
        let mut chars = title.chars();
        chars.next();
        chars.next_back();
        return Ok(Some(regex_helper::unescape(chars.as_str())?));
    }

    Ok(None)
}

/// `parsePartialLinkTitle($cursor, $endDelimiter)`.
pub fn parse_partial_link_title(
    cursor: &mut Cursor,
    end_delimiter: &str,
) -> Result<Option<String>> {
    // spec: a parenthesized title may only contain `(` or `)` if
    // backslash-escaped
    let quote = |s: &str| {
        String::from_utf8_lossy(&regex::preg_quote(s.as_bytes(), Some(b'/'))).into_owned()
    };
    let excluded = quote(if end_delimiter == ")" {
        "()"
    } else {
        end_delimiter
    });
    let end_delimiter = quote(end_delimiter);
    let regex = format!(
        "/(?:{}|[^{excluded}\\x00\\\\]++|\\\\)*+(?:{end_delimiter})?/",
        regex_helper::PARTIAL_ESCAPED_CHAR
    );
    let Some(partial_title) = cursor.match_in_place(&regex)? else {
        return Ok(None);
    };

    Ok(Some(regex_helper::unescape(&partial_title)?))
}

/// The destination and title of an inline link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlineLink {
    /// The destination.
    pub url: String,
    /// The title, or `""`.
    pub title: String,
}

/// `parseInlineLink($cursor)`: the parenthesized destination and title that
/// follow an inline link's text. When there is no match, the cursor is not
/// moved.
pub fn parse_inline_link(cursor: &mut Cursor) -> Result<Option<InlineLink>> {
    if cursor.get_current_character() != Some("(") {
        return Ok(None);
    }

    let previous_state = cursor.save_state();

    cursor.advance_by(1, false);
    skip_spaces_tabs_and_newline(cursor);
    let Some(url) = parse_link_destination(cursor)? else {
        cursor.restore_state(previous_state);

        return Ok(None);
    };

    skip_spaces_tabs_and_newline(cursor);
    let previous_character = cursor.peek(-1).unwrap_or("").to_owned();

    // make sure there's a space before the title:
    let title = if preg::is_match(regex_helper::REGEX_WHITESPACE_CHAR, &previous_character)? {
        parse_link_title(cursor)?.unwrap_or_default()
    } else {
        String::new()
    };

    skip_spaces_tabs_and_newline(cursor);

    if cursor.get_current_character() != Some(")") {
        cursor.restore_state(previous_state);

        return Ok(None);
    }

    cursor.advance_by(1, false);

    Ok(Some(InlineLink { url, title }))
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

/// `manuallyParseLinkDestination($cursor)`.
fn manually_parse_link_destination(cursor: &mut Cursor) -> Option<String> {
    // The destination always ends at the first whitespace or unbalanced ")",
    // so scan the line in place from the cursor.
    let line = cursor.get_line().as_bytes();
    let start = cursor.get_byte_position();
    let mut open_parens = 0;
    let len = line.len().saturating_sub(start);
    let mut last = None;
    let mut i = 0;
    while i < len {
        let c = line[start + i];
        last = Some(c);
        if c == b'\\'
            && i + 1 < len
            && regex_helper::is_escapable(&char::from(line[start + i + 1]).to_string())
        {
            i += 1;
        } else if c == b'(' {
            open_parens += 1;
            // Limit to 32 nested parens for pathological cases
            if open_parens > 32 {
                return None;
            }
        } else if c == b')' {
            if open_parens < 1 {
                break;
            }

            open_parens -= 1;
        } else if c <= 32 && regex_helper::is_whitespace(&char::from(c).to_string()) {
            break;
        }
        i += 1;
    }

    if open_parens != 0 {
        return None;
    }

    if i == 0 && last != Some(b')') {
        return None;
    }

    let destination = String::from_utf8_lossy(&line[start..start + i]).into_owned();
    cursor.advance_by(mb::strlen(&destination), false);

    Some(destination)
}

/// `parseDestinationBraces($cursor)`.
fn parse_destination_braces(cursor: &mut Cursor) -> Result<Option<String>> {
    let line = cursor.get_line().as_bytes();
    let start = cursor.get_byte_position();
    let mut end = start + 1;

    loop {
        end += line.get(end..).map_or(0, |rest| {
            rest.iter()
                .take_while(|b| !b"<>\n\\\x00".contains(b))
                .count()
        });
        let char = line.get(end).copied();
        if char == Some(b'>') {
            break;
        }

        // A backslash escapes the next byte unless it's a line break; any
        // other stop means no closing `>`
        if char != Some(b'\\') || line.get(end + 1).is_none_or(|&b| b == b'\n') {
            return Ok(None);
        }

        end += 2;
    }

    let destination = String::from_utf8_lossy(&line[start + 1..end]).into_owned();
    cursor.advance_by(mb::strlen(&destination) + 2, false);

    Ok(Some(url_encoder::unescape_and_encode(
        &regex_helper::unescape(&destination)?,
    )))
}
