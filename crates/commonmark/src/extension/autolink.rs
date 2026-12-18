//! `AutolinkExtension`: bare URLs and email addresses become links.
//!
//! Upstream: league/commonmark src/Extension/Autolink/AutolinkExtension.php src/Extension/Autolink/EmailAutolinkParser.php src/Extension/Autolink/UrlAutolinkParser.php

#![expect(
    clippy::disallowed_types,
    reason = "the parsers are shared like PHP objects by the environment"
)]

use std::cell::Cell;
use std::rc::Rc;

use php_value::{PhpArray, Value, ops};

use crate::config::{Configuration, Expect};
use crate::environment::{Aware, Environment, ExtensionInterface};
use crate::exception::Result;
use crate::extension::common_mark::node::inline::Link;
use crate::parser::InlineParserContext;
use crate::parser::inline::{InlineParserInterface, InlineParserMatch};
use crate::util::{mb, preg};

/// `AutolinkExtension`.
#[derive(Debug, Default, Clone, Copy)]
pub struct AutolinkExtension;

/// `(string) $value`.
fn to_string(value: &Value) -> String {
    ops::to_string(value).map_or_else(|_| String::new(), |s| s.to_string_lossy().into_owned())
}

impl ExtensionInterface for AutolinkExtension {
    fn configure_schema(&self, builder: &mut Configuration) {
        let mut protocols = PhpArray::new();
        for protocol in ["http", "https", "ftp"] {
            let _ = protocols.push(Value::from(protocol));
        }
        builder.add_schema(
            "autolink",
            Expect::structure([
                (
                    "allowed_protocols",
                    Expect::list_of(Expect::string())
                        .default(protocols)
                        .merge_defaults(false),
                ),
                ("default_protocol", Expect::string().default("http")),
            ]),
        );
    }

    fn register(&self, environment: &Environment) -> Result<()> {
        let configuration = environment.get_configuration();
        let allowed_protocols: Vec<String> =
            match configuration.get("autolink.allowed_protocols")? {
                Value::Array(protocols) => protocols.values().map(to_string).collect(),
                _ => Vec::new(),
            };
        let default_protocol = to_string(&configuration.get("autolink.default_protocol")?);

        environment.add_inline_parser(Rc::new(EmailAutolinkParser), 0)?;
        environment.add_inline_parser(
            Rc::new(UrlAutolinkParser::new(
                &allowed_protocols,
                &default_protocol,
            )),
            0,
        )?;
        Ok(())
    }
}

/// `EmailAutolinkParser`.
#[derive(Debug, Default, Clone, Copy)]
pub struct EmailAutolinkParser;

impl EmailAutolinkParser {
    // A local part can only start where a run of local-part characters starts, or where the previous
    // match ended (\G), so each run is scanned once rather than once per character
    const REGEX: &str =
        r"(?:\G|(?<![A-Za-z0-9.\-_+]))[A-Za-z0-9.\-_+]++@[A-Za-z0-9\-_]++\.[A-Za-z0-9\-_.]++";
}

impl Aware for EmailAutolinkParser {}

impl InlineParserInterface for EmailAutolinkParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        // Case-sensitive so that [A-Za-z] can't match non-ASCII letters such as the Kelvin sign, which
        // would make the byte length used by parse() differ from the character length
        InlineParserMatch::regex(Self::REGEX).case_sensitive()
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        let mut email = inline_context.get_full_match();

        // The last character cannot be - or _
        if email.ends_with(['-', '_']) {
            return Ok(false);
        }

        // Does the URL end with punctuation that should be stripped?
        if let Some(stripped) = email.strip_suffix('.') {
            email = stripped;
        }

        let email = email.to_owned();
        // The match is ASCII, so its byte length is its character length
        inline_context
            .get_cursor()
            .advance_by(i64::try_from(email.len()).unwrap_or(i64::MAX), false);
        let link = Link::node(format!("mailto:{email}"), Some(&email), None)?;
        inline_context.get_container().append_child(&link)?;

        Ok(true)
    }
}

/// `UrlAutolinkParser`.
#[derive(Debug)]
pub struct UrlAutolinkParser {
    prefixes: Vec<String>,
    final_regex: String,
    default_protocol: String,
    /// The cursor whose paragraph made PCRE give up (backtrack/recursion limit); later prefixes in that
    /// paragraph are not autolinked, since each would hit the same limit after another long scan
    failed_cursor: Cell<Option<u64>>,
}

impl Default for UrlAutolinkParser {
    fn default() -> Self {
        Self::new(&["http", "https", "ftp"], "http")
    }
}

/// `UrlAutolinkParser::ALLOWED_AFTER` (`None` is the start of the line).
const ALLOWED_AFTER: [Option<&str>; 11] = [
    None,
    Some(" "),
    Some("\t"),
    Some("\n"),
    Some("\x0b"),
    Some("\x0c"),
    Some("\x0d"),
    Some("*"),
    Some("_"),
    Some("~"),
    Some("("),
];

// RegEx adapted from https://github.com/symfony/symfony/blob/6.3/src/Symfony/Component/Validator/Constraints/UrlValidator.php
const REGEX: &str = r#"~
        (
            # Must start with a supported scheme + auth, or "www"
            (?:
                (?:%s)://                                                                                  # protocol
                (?:(?:(?:[\_\.\pL\pN-]++|%%[0-9A-Fa-f]{2})++:)?((?:[\_\.\pL\pN-]++|%%[0-9A-Fa-f]{2})++)@)? # basic auth
            |www\.)
            (?:
                (?:
                    (?:xn--[a-z0-9-]++\.)*+xn--[a-z0-9-]++            # a domain name using punycode
                        |
                    (?:[\pL\pN\pS\pM\-\_]++\.){1,127}[\pL\pN\pM]++    # a multi-level domain name; total length must be 253 bytes or less
                        |
                    [a-z0-9\-\_]++                                    # a single-level domain name
                )\.?
                    |                                                 # or
                \d{1,3}\.\d{1,3}\.\d{1,3}\.\d{1,3}                    # an IP address
                    |                                                 # or
                \[
                    (?:(?:(?:(?:(?:(?:(?:[0-9a-f]{1,4})):){6})(?:(?:(?:(?:(?:[0-9a-f]{1,4})):(?:(?:[0-9a-f]{1,4})))|(?:(?:(?:(?:(?:25[0-5]|(?:[1-9]|1[0-9]|2[0-4])?[0-9]))\.){3}(?:(?:25[0-5]|(?:[1-9]|1[0-9]|2[0-4])?[0-9])))))))|(?:(?:::(?:(?:(?:[0-9a-f]{1,4})):){5})(?:(?:(?:(?:(?:[0-9a-f]{1,4})):(?:(?:[0-9a-f]{1,4})))|(?:(?:(?:(?:(?:25[0-5]|(?:[1-9]|1[0-9]|2[0-4])?[0-9]))\.){3}(?:(?:25[0-5]|(?:[1-9]|1[0-9]|2[0-4])?[0-9])))))))|(?:(?:(?:(?:(?:[0-9a-f]{1,4})))?::(?:(?:(?:[0-9a-f]{1,4})):){4})(?:(?:(?:(?:(?:[0-9a-f]{1,4})):(?:(?:[0-9a-f]{1,4})))|(?:(?:(?:(?:(?:25[0-5]|(?:[1-9]|1[0-9]|2[0-4])?[0-9]))\.){3}(?:(?:25[0-5]|(?:[1-9]|1[0-9]|2[0-4])?[0-9])))))))|(?:(?:(?:(?:(?:(?:[0-9a-f]{1,4})):){0,1}(?:(?:[0-9a-f]{1,4})))?::(?:(?:(?:[0-9a-f]{1,4})):){3})(?:(?:(?:(?:(?:[0-9a-f]{1,4})):(?:(?:[0-9a-f]{1,4})))|(?:(?:(?:(?:(?:25[0-5]|(?:[1-9]|1[0-9]|2[0-4])?[0-9]))\.){3}(?:(?:25[0-5]|(?:[1-9]|1[0-9]|2[0-4])?[0-9])))))))|(?:(?:(?:(?:(?:(?:[0-9a-f]{1,4})):){0,2}(?:(?:[0-9a-f]{1,4})))?::(?:(?:(?:[0-9a-f]{1,4})):){2})(?:(?:(?:(?:(?:[0-9a-f]{1,4})):(?:(?:[0-9a-f]{1,4})))|(?:(?:(?:(?:(?:25[0-5]|(?:[1-9]|1[0-9]|2[0-4])?[0-9]))\.){3}(?:(?:25[0-5]|(?:[1-9]|1[0-9]|2[0-4])?[0-9])))))))|(?:(?:(?:(?:(?:(?:[0-9a-f]{1,4})):){0,3}(?:(?:[0-9a-f]{1,4})))?::(?:(?:[0-9a-f]{1,4})):)(?:(?:(?:(?:(?:[0-9a-f]{1,4})):(?:(?:[0-9a-f]{1,4})))|(?:(?:(?:(?:(?:25[0-5]|(?:[1-9]|1[0-9]|2[0-4])?[0-9]))\.){3}(?:(?:25[0-5]|(?:[1-9]|1[0-9]|2[0-4])?[0-9])))))))|(?:(?:(?:(?:(?:(?:[0-9a-f]{1,4})):){0,4}(?:(?:[0-9a-f]{1,4})))?::)(?:(?:(?:(?:(?:[0-9a-f]{1,4})):(?:(?:[0-9a-f]{1,4})))|(?:(?:(?:(?:(?:25[0-5]|(?:[1-9]|1[0-9]|2[0-4])?[0-9]))\.){3}(?:(?:25[0-5]|(?:[1-9]|1[0-9]|2[0-4])?[0-9])))))))|(?:(?:(?:(?:(?:(?:[0-9a-f]{1,4})):){0,5}(?:(?:[0-9a-f]{1,4})))?::)(?:(?:[0-9a-f]{1,4})))|(?:(?:(?:(?:(?:(?:[0-9a-f]{1,4})):){0,6}(?:(?:[0-9a-f]{1,4})))?::))))
                \]  # an IPv6 address
            )
            (?::[0-9]++)?                                                         # a port (optional)
            (?:/ (?:[\pL\pN\-._\~!$&'()*+,;=:@/]++|%%[0-9A-Fa-f]{2})*+ )?+       # a path
            (?:\? (?:[\pL\pN\-._\~!$&'\[\]()*+,;=:@/?]++|%%[0-9A-Fa-f]{2})*+ )?+ # a query (optional)
            (?:\# (?:[\pL\pN\-._\~!$&'()*+,;=:@/?]++|%%[0-9A-Fa-f]{2})*+ )?+     # a fragment (optional)
        )~ixuA"#;

/// `sprintf(self::REGEX, $protocols)`: `%s` is the protocols, `%%` a `%`.
fn final_regex(protocols: &str) -> String {
    let mut regex = String::with_capacity(REGEX.len() + protocols.len());
    let mut chars = REGEX.chars();
    while let Some(c) = chars.next() {
        if c != '%' {
            regex.push(c);
            continue;
        }
        match chars.next() {
            Some('s') => regex.push_str(protocols),
            Some(other) => regex.push(other),
            None => {}
        }
    }
    regex
}

impl UrlAutolinkParser {
    /// `new UrlAutolinkParser($allowedProtocols, $defaultProtocol)`.
    pub fn new<S: AsRef<str>>(allowed_protocols: &[S], default_protocol: &str) -> Self {
        let protocols: Vec<&str> = allowed_protocols.iter().map(AsRef::as_ref).collect();
        let mut prefixes = vec!["www.".to_owned()];
        prefixes.extend(protocols.iter().map(|protocol| format!("{protocol}://")));

        Self {
            prefixes,
            final_regex: final_regex(&protocols.join("|")),
            default_protocol: default_protocol.to_owned(),
            failed_cursor: Cell::new(None),
        }
    }

    /// `diffParens($content)`.
    fn diff_parens(content: &str) -> usize {
        // Scan the entire autolink for the total number of parentheses.
        // If there is a greater number of closing parentheses than opening ones,
        // we don’t consider ANY of the last characters as part of the autolink,
        // in order to facilitate including an autolink inside a parenthesis.
        let opening = content.matches('(').count();
        let closing = content.matches(')').count();

        closing.saturating_sub(opening)
    }
}

impl Aware for UrlAutolinkParser {}

impl InlineParserInterface for UrlAutolinkParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        let prefixes: Vec<&str> = self.prefixes.iter().map(String::as_str).collect();
        InlineParserMatch::one_of(&prefixes)
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        let cursor_id = inline_context.get_cursor_id();
        let cursor = inline_context.get_cursor();

        // Autolinks can only come at the beginning of a line, after whitespace, or certain delimiting characters
        let previous_char = cursor.peek(-1);
        if !ALLOWED_AFTER.contains(&previous_char) {
            return Ok(false);
        }

        if self.failed_cursor.get() == Some(cursor_id) {
            return Ok(false);
        }

        // Check if we have a valid URL. The regex is anchored (the "A" modifier) and matched
        // against the full line at the current byte offset rather than against a fresh copy of
        // the remaining text. This avoids re-allocating and re-validating (the "u" modifier) the
        // entire remainder on every prefix occurrence, which would otherwise be quadratic.
        // php2rust_regex anchors "A" at the start of the subject rather than at the offset, so
        // the remainder is borrowed instead (no copy, and the regex has no lookbehind).
        let remainder = cursor
            .get_line()
            .get(cursor.get_byte_position()..)
            .unwrap_or_default();
        let Ok(result) = preg::match_at(&self.final_regex, remainder, 0) else {
            self.failed_cursor.set(Some(cursor_id));
            return Ok(false);
        };
        let Some((start, end)) = result.and_then(|groups| groups.first().copied().flatten()) else {
            return Ok(false);
        };
        let matched = remainder.get(start..end).unwrap_or_default();

        // Strip trailing punctuation; it's left on the cursor to be parsed as text
        let mut url = matched.trim_end_matches(['?', '!', '.', ',', ':', '*', '_', '~']);

        // Does the URL end with something that looks like an entity reference?
        if url.ends_with(';')
            && let Some((_, offset)) = preg::find("/&[A-Za-z0-9]++;$/D", url, 0)?
            && offset > 0
        {
            url = url.get(..offset).unwrap_or_default();
        }

        // Does the URL need unmatched parens chopped off?
        if url.ends_with(')') {
            let diff = Self::diff_parens(url);
            if diff > 0 {
                url = url
                    .get(..url.len().saturating_sub(diff))
                    .unwrap_or_default();
            }
        }

        let link_url = url.to_owned();
        cursor.advance_by(mb::strlen(&link_url), false);

        // Auto-prefix 'http(s)://' onto 'www' URLs
        let link = if link_url.starts_with("www.") {
            Link::node(
                format!("{}://{link_url}", self.default_protocol),
                Some(&link_url),
                None,
            )?
        } else {
            Link::node(link_url.clone(), Some(&link_url), None)?
        };
        inline_context.get_container().append_child(&link)?;

        Ok(true)
    }
}
