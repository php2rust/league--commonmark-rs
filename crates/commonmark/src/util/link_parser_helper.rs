//! `LinkParserHelper`: link destinations, labels and titles.
//!
//! Upstream: league/commonmark src/Util/LinkParserHelper.php

use php2rs_compatibility_tools::regex;

use super::{mb, regex_helper, url_encoder};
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
    let Some(matched) = cursor.match_in_place(r"/\G\[(?:[^\\\[\]]|\\.){0,1000}\]/")? else {
        return Ok(0);
    };

    let length = mb::strlen(&matched);

    if length > 1001 {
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
