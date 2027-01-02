//! `RegexHelper`: the regular expressions of the CommonMark grammar and
//! helpers around them. The constants hold exactly the strings upstream's
//! constants evaluate to (printed by PHP 8.4.27).
//!
//! Upstream: league/commonmark src/Util/RegexHelper.php

use super::html5_entity_decoder::Html5EntityDecoder;
use super::{mb, preg};
use crate::exception::{Error, Result};
use crate::extension::common_mark::node::block::html_block;

/// `RegexHelper::PARTIAL_ENTITY`.
pub const PARTIAL_ENTITY: &str = r"&(?>#x[a-f0-9]{1,6}|#[0-9]{1,7}|[a-z][a-z0-9]{1,31});";
/// `RegexHelper::PARTIAL_ESCAPABLE`.
pub const PARTIAL_ESCAPABLE: &str = r##"[!"#$%&'()*+,.\/:;<=>?@[\\\]^_`{|}~-]"##;
/// `RegexHelper::PARTIAL_ESCAPED_CHAR`.
pub const PARTIAL_ESCAPED_CHAR: &str = r##"\\[!"#$%&'()*+,.\/:;<=>?@[\\\]^_`{|}~-]"##;
/// `RegexHelper::PARTIAL_IN_DOUBLE_QUOTES`.
pub const PARTIAL_IN_DOUBLE_QUOTES: &str =
    r##""(\\[!"#$%&'()*+,.\/:;<=>?@[\\\]^_`{|}~-]|[^"\x00])*""##;
/// `RegexHelper::PARTIAL_IN_SINGLE_QUOTES`.
pub const PARTIAL_IN_SINGLE_QUOTES: &str =
    r##"'(\\[!"#$%&'()*+,.\/:;<=>?@[\\\]^_`{|}~-]|[^'\x00])*'"##;
/// `RegexHelper::PARTIAL_IN_PARENS`.
pub const PARTIAL_IN_PARENS: &str = r##"\((\\[!"#$%&'()*+,.\/:;<=>?@[\\\]^_`{|}~-]|[^)\x00])*\)"##;
/// `RegexHelper::PARTIAL_REG_CHAR`.
pub const PARTIAL_REG_CHAR: &str = r"[^\\()\x00-\x20]";
/// `RegexHelper::PARTIAL_IN_PARENS_NOSP`.
pub const PARTIAL_IN_PARENS_NOSP: &str =
    r##"\(([^\\()\x00-\x20]|\\[!"#$%&'()*+,.\/:;<=>?@[\\\]^_`{|}~-]|\\)*\)"##;
/// `RegexHelper::PARTIAL_TAGNAME`.
pub const PARTIAL_TAGNAME: &str = r"[A-Za-z][A-Za-z0-9-]*+";
/// `RegexHelper::PARTIAL_BLOCKTAGNAME`.
pub const PARTIAL_BLOCKTAGNAME: &str = r"(?:address|article|aside|base|basefont|blockquote|body|caption|center|col|colgroup|dd|details|dialog|dir|div|dl|dt|fieldset|figcaption|figure|footer|form|frame|frameset|h1|head|header|hr|html|iframe|legend|li|link|main|menu|menuitem|nav|noframes|ol|optgroup|option|p|param|search|section|summary|table|tbody|td|tfoot|th|thead|title|tr|track|ul)";
/// `RegexHelper::PARTIAL_ATTRIBUTENAME`.
pub const PARTIAL_ATTRIBUTENAME: &str = r"[A-Za-z_:][A-Za-z0-9:._-]*";
/// `RegexHelper::PARTIAL_UNQUOTEDVALUE`.
pub const PARTIAL_UNQUOTEDVALUE: &str = r#"[^"'=<>`\x00-\x20]+"#;
/// `RegexHelper::PARTIAL_SINGLEQUOTEDVALUE`.
pub const PARTIAL_SINGLEQUOTEDVALUE: &str = r"'[^']*'";
/// `RegexHelper::PARTIAL_DOUBLEQUOTEDVALUE`.
pub const PARTIAL_DOUBLEQUOTEDVALUE: &str = r#""[^"]*""#;
/// `RegexHelper::PARTIAL_ATTRIBUTEVALUE`.
pub const PARTIAL_ATTRIBUTEVALUE: &str = r#"(?:[^"'=<>`\x00-\x20]+|'[^']*'|"[^"]*")"#;
/// `RegexHelper::PARTIAL_ATTRIBUTEVALUESPEC`.
pub const PARTIAL_ATTRIBUTEVALUESPEC: &str =
    r#"(?:\s*=\s*(?:[^"'=<>`\x00-\x20]+|'[^']*'|"[^"]*"))"#;
/// `RegexHelper::PARTIAL_ATTRIBUTE`.
pub const PARTIAL_ATTRIBUTE: &str =
    r#"(?:\s+[A-Za-z_:][A-Za-z0-9:._-]*(?:\s*=\s*(?:[^"'=<>`\x00-\x20]+|'[^']*'|"[^"]*"))?)"#;
/// `RegexHelper::PARTIAL_OPENTAG`.
pub const PARTIAL_OPENTAG: &str = r#"<[A-Za-z][A-Za-z0-9-]*+(?:\s+[A-Za-z_:][A-Za-z0-9:._-]*(?:\s*=\s*(?:[^"'=<>`\x00-\x20]+|'[^']*'|"[^"]*"))?)*+\s*+\/?+>"#;
/// `RegexHelper::PARTIAL_CLOSETAG`.
pub const PARTIAL_CLOSETAG: &str = r"<\/[A-Za-z][A-Za-z0-9-]*+\s*+[>]";
/// `RegexHelper::PARTIAL_OPENBLOCKTAG`.
pub const PARTIAL_OPENBLOCKTAG: &str = r#"<(?:address|article|aside|base|basefont|blockquote|body|caption|center|col|colgroup|dd|details|dialog|dir|div|dl|dt|fieldset|figcaption|figure|footer|form|frame|frameset|h1|head|header|hr|html|iframe|legend|li|link|main|menu|menuitem|nav|noframes|ol|optgroup|option|p|param|search|section|summary|table|tbody|td|tfoot|th|thead|title|tr|track|ul)(?:\s+[A-Za-z_:][A-Za-z0-9:._-]*(?:\s*=\s*(?:[^"'=<>`\x00-\x20]+|'[^']*'|"[^"]*"))?)*+\s*+\/?+>"#;
/// `RegexHelper::PARTIAL_CLOSEBLOCKTAG`.
pub const PARTIAL_CLOSEBLOCKTAG: &str = r"<\/(?:address|article|aside|base|basefont|blockquote|body|caption|center|col|colgroup|dd|details|dialog|dir|div|dl|dt|fieldset|figcaption|figure|footer|form|frame|frameset|h1|head|header|hr|html|iframe|legend|li|link|main|menu|menuitem|nav|noframes|ol|optgroup|option|p|param|search|section|summary|table|tbody|td|tfoot|th|thead|title|tr|track|ul)\s*+[>]";
/// `RegexHelper::PARTIAL_HTMLCOMMENT`.
pub const PARTIAL_HTMLCOMMENT: &str = r"(?:<!-->|<!--->|<!--[\s\S]*?-->)";
/// `RegexHelper::PARTIAL_PROCESSINGINSTRUCTION`.
pub const PARTIAL_PROCESSINGINSTRUCTION: &str = r"[<][?][\s\S]*?[?][>]";
/// `RegexHelper::PARTIAL_DECLARATION`.
pub const PARTIAL_DECLARATION: &str = r"<![A-Za-z][^>]*+>";
/// `RegexHelper::PARTIAL_CDATA`.
pub const PARTIAL_CDATA: &str = r"<!\[CDATA\[[\s\S]*?]\]>";
/// `RegexHelper::PARTIAL_HTMLTAG`.
pub const PARTIAL_HTMLTAG: &str = r#"(?:<[A-Za-z][A-Za-z0-9-]*+(?:\s+[A-Za-z_:][A-Za-z0-9:._-]*(?:\s*=\s*(?:[^"'=<>`\x00-\x20]+|'[^']*'|"[^"]*"))?)*+\s*+\/?+>|<\/[A-Za-z][A-Za-z0-9-]*+\s*+[>]|(?:<!-->|<!--->|<!--[\s\S]*?-->)|[<][?][\s\S]*?[?][>]|<![A-Za-z][^>]*+>|<!\[CDATA\[[\s\S]*?]\]>)"#;
/// `RegexHelper::PARTIAL_HTMLBLOCKOPEN`.
pub const PARTIAL_HTMLBLOCKOPEN: &str = r"<(?:(?:address|article|aside|base|basefont|blockquote|body|caption|center|col|colgroup|dd|details|dialog|dir|div|dl|dt|fieldset|figcaption|figure|footer|form|frame|frameset|h1|head|header|hr|html|iframe|legend|li|link|main|menu|menuitem|nav|noframes|ol|optgroup|option|p|param|search|section|summary|table|tbody|td|tfoot|th|thead|title|tr|track|ul)(?:[\s\/>]|$)|\/(?:address|article|aside|base|basefont|blockquote|body|caption|center|col|colgroup|dd|details|dialog|dir|div|dl|dt|fieldset|figcaption|figure|footer|form|frame|frameset|h1|head|header|hr|html|iframe|legend|li|link|main|menu|menuitem|nav|noframes|ol|optgroup|option|p|param|search|section|summary|table|tbody|td|tfoot|th|thead|title|tr|track|ul)(?:[\s>]|$)|[?!])";
/// `RegexHelper::PARTIAL_LINK_TITLE_UNANCHORED`.
pub const PARTIAL_LINK_TITLE_UNANCHORED: &str = r##"(?:"(\\[!"#$%&'()*+,.\/:;<=>?@[\\\]^_`{|}~-]|[^"\x00])*+"|'(\\[!"#$%&'()*+,.\/:;<=>?@[\\\]^_`{|}~-]|[^'\x00])*+'|\((\\[!"#$%&'()*+,.\/:;<=>?@[\\\]^_`{|}~-]|[^()\x00])*+\))"##;
/// `RegexHelper::PARTIAL_LINK_TITLE`.
pub const PARTIAL_LINK_TITLE: &str = r##"^(?:"(\\[!"#$%&'()*+,.\/:;<=>?@[\\\]^_`{|}~-]|[^"\x00])*+"|'(\\[!"#$%&'()*+,.\/:;<=>?@[\\\]^_`{|}~-]|[^'\x00])*+'|\((\\[!"#$%&'()*+,.\/:;<=>?@[\\\]^_`{|}~-]|[^()\x00])*+\))"##;
/// `RegexHelper::REGEX_PUNCTUATION`.
pub const REGEX_PUNCTUATION: &str = r"/^[\p{P}\p{S}]/u";
/// `RegexHelper::REGEX_UNSAFE_PROTOCOL`.
pub const REGEX_UNSAFE_PROTOCOL: &str = r"/^(?:javascript|vbscript|file|data):/i";
/// `RegexHelper::REGEX_SAFE_DATA_PROTOCOL`.
pub const REGEX_SAFE_DATA_PROTOCOL: &str = r"/^data:image\/(?:png|gif|jpeg|webp)[;,]/i";
/// `RegexHelper::REGEX_NON_SPACE`.
pub const REGEX_NON_SPACE: &str = r"/[^ \t\f\v\r\n]/";
/// `RegexHelper::REGEX_WHITESPACE_CHAR`.
pub const REGEX_WHITESPACE_CHAR: &str = r"/^[ \t\n\x0b\x0c\x0d]/";
/// `RegexHelper::REGEX_UNICODE_WHITESPACE_CHAR`.
pub const REGEX_UNICODE_WHITESPACE_CHAR: &str = r"/^[\p{Zs}\t\n\f\r]/u";
/// `RegexHelper::REGEX_THEMATIC_BREAK`.
pub const REGEX_THEMATIC_BREAK: &str =
    r"/^(?:(?:\*[ \t]*+){3,}+|(?:_[ \t]*+){3,}+|(?:-[ \t]*+){3,}+)$/";
/// `RegexHelper::PARTIAL_LINK_DESTINATION_BRACES`.
pub const PARTIAL_LINK_DESTINATION_BRACES: &str = r"(?:<(?:[^<>\n\\\x00]++|\\.)*+>)";
/// `RegexHelper::REGEX_LINK_DESTINATION_BRACES`.
pub const REGEX_LINK_DESTINATION_BRACES: &str = r"/^(?:<(?:[^<>\n\\\x00]|\\.)*>)/";

/// `preg_match($pattern, $subject) === 1`.
///
/// # Errors
///
/// When the pattern cannot be matched.
pub fn matches(pattern: &str, subject: &str) -> Result<bool> {
    preg::is_match(pattern, subject)
}

/// `isEscapable($character)`.
pub fn is_escapable(character: &str) -> bool {
    // The class is the ASCII punctuation characters; the pattern is not
    // anchored, so one anywhere in the string matches.
    character.chars().any(|c| c.is_ascii_punctuation())
}

/// `isWhitespace($character)`: one of `" \t\n\x0b\x0c\x0d"`
/// (`strpos()` also finds a longer string made of them).
pub fn is_whitespace(character: &str) -> bool {
    !character.is_empty() && " \t\n\x0b\x0c\x0d".contains(character)
}

/// `isLetter($character)`.
pub fn is_letter(character: Option<&str>) -> bool {
    character.is_some_and(|c| c.chars().any(mb::is_letter))
}

/// `matchAt($regex, $string, $offset)`: the character position of the
/// first match in `string` from character `offset`.
pub fn match_at(regex: &str, string: &str, offset: i64) -> Result<Option<i64>> {
    let string = mb::substr(string, offset, None);
    let Some((_, byte)) = preg::find(regex, &string, 0)? else {
        return Ok(None);
    };

    // PREG_OFFSET_CAPTURE always returns the byte offset, not the char offset
    let char_pos = mb::strlen(string.get(..byte).unwrap_or(""));

    Ok(Some(offset + char_pos))
}

/// `matchFirst($pattern, $subject, $offset)`: the groups of the first
/// match from byte `offset` (unmatched trailing groups left out, as
/// `preg_match_all()` gives them).
pub fn match_first(pattern: &str, subject: &str, offset: usize) -> Result<Option<Vec<String>>> {
    let subject = subject.get(offset..).unwrap_or("");
    let Some(groups) = preg::captures(pattern, subject)? else {
        return Ok(None);
    };
    let last = groups
        .iter()
        .rposition(Option::is_some)
        .map_or(0, |i| i + 1);
    let matches: Vec<String> = groups
        .into_iter()
        .take(last)
        .map(Option::unwrap_or_default)
        .collect();
    Ok(if matches.is_empty() {
        None
    } else {
        Some(matches)
    })
}

/// `unescape($string)`: backslash escapes and entities.
///
/// Both are replaced in one pass, so the `&` of an escaped entity such as
/// `\&copy;` does not start a new entity.
pub fn unescape(string: &str) -> Result<String> {
    // The pattern cannot match without one of these characters, and
    // the regex port counts backtracking over the whole subject, so long
    // strings without them are not searched.
    if !string.contains(['\\', '&']) {
        return Ok(string.to_owned());
    }

    preg::replace_callback(
        &format!("/\\\\({PARTIAL_ESCAPABLE})|{PARTIAL_ENTITY}/i"),
        string,
        |matches| {
            matches.get(1).copied().flatten().map_or_else(
                || Html5EntityDecoder::decode(matches[0].unwrap_or("")),
                ToOwned::to_owned,
            )
        },
    )
}

/// `getHtmlBlockOpenRegex($type)`.
pub fn get_html_block_open_regex(r#type: i64) -> Result<&'static str> {
    Ok(match r#type {
        html_block::TYPE_1_CODE_CONTAINER => r"/^<(?:script|pre|textarea|style)(?:\s|>|$)/i",
        html_block::TYPE_2_COMMENT => r"/^<!--/",
        html_block::TYPE_3 => r"/^<[?]/",
        html_block::TYPE_4 => r"/^<![A-Z]/i",
        html_block::TYPE_5_CDATA => r"/^<!\[CDATA\[/",
        html_block::TYPE_6_BLOCK_ELEMENT => {
            r"%^</?+(?:address|article|aside|base|basefont|blockquote|body|caption|center|col|colgroup|dd|details|dialog|dir|div|dl|dt|fieldset|figcaption|figure|footer|form|frame|frameset|h[123456]|head|header|hr|html|iframe|legend|li|link|main|menu|menuitem|nav|noframes|ol|optgroup|option|p|param|search|section|summary|table|tbody|td|tfoot|th|thead|title|tr|track|ul)(?:\s++|[/]?+[>]|$)%i"
        }
        html_block::TYPE_7_MISC_ELEMENT => {
            r#"/^(?:<[A-Za-z][A-Za-z0-9-]*+(?:\s+[A-Za-z_:][A-Za-z0-9:._-]*(?:\s*=\s*(?:[^"'=<>`\x00-\x20]+|'[^']*'|"[^"]*"))?)*+\s*+\/?+>|<\/[A-Za-z][A-Za-z0-9-]*+\s*+[>])\s*$/i"#
        }
        _ => return Err(Error::InvalidArgument("Invalid HTML block type".to_owned())),
    })
}

/// `getHtmlBlockCloseRegex($type)`.
pub fn get_html_block_close_regex(r#type: i64) -> Result<&'static str> {
    Ok(match r#type {
        html_block::TYPE_1_CODE_CONTAINER => r"%<\/(?:script|pre|textarea|style)>%i",
        html_block::TYPE_2_COMMENT => r"/-->/",
        html_block::TYPE_3 => r"/\?>/",
        html_block::TYPE_4 => r"/>/",
        html_block::TYPE_5_CDATA => r"/\]\]>/",
        _ => return Err(Error::InvalidArgument("Invalid HTML block type".to_owned())),
    })
}

/// `isLinkPotentiallyUnsafe($url)`.
pub fn is_link_potentially_unsafe(url: &str) -> Result<bool> {
    // Browsers discard these bytes before resolving the scheme (see the WHATWG
    // URL Standard's "basic URL parser", steps 1 and 3), so `java<TAB>script:`
    // and `<0x01>javascript:` reach the user as `javascript:` and must be
    // treated as such here too
    let url: String = url
        .chars()
        .filter(|c| !matches!(c, '\t' | '\n' | '\r'))
        .collect();
    let url = url.trim_start_matches(|c| c <= '\x20');

    Ok(preg::is_match(REGEX_UNSAFE_PROTOCOL, url)?
        && !preg::is_match(REGEX_SAFE_DATA_PROTOCOL, url)?)
}
