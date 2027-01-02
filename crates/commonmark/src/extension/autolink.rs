//! `AutolinkExtension`: bare URLs and email addresses become links.
//!
//! Upstream: league/commonmark src/Extension/Autolink/AutolinkExtension.php src/Extension/Autolink/EmailAutolinkCandidate.php src/Extension/Autolink/EmailAutolinkCandidateListener.php src/Extension/Autolink/EmailAutolinkCandidateRenderer.php src/Extension/Autolink/EmailAutolinkParser.php src/Extension/Autolink/UrlAutolinkParser.php

#![expect(
    clippy::disallowed_types,
    reason = "the parsers are shared like PHP objects by the environment"
)]

use std::cell::Cell;
use std::rc::Rc;
use std::sync::LazyLock;

use php2rs_compatibility_tools::regex;
use php2rs_compatibility_tools::value::{PhpArray, Value, ops};

use crate::config::{Configuration, Expect};
use crate::environment::{Aware, Environment, ExtensionInterface};
use crate::event::{DOCUMENT_PARSED_EVENT, DocumentParsedEvent};
use crate::exception::Result;
use crate::extension::common_mark::node::inline::{ABSTRACT_WEB_RESOURCE, Link};
use crate::node::inline::Text;
use crate::node::{ABSTRACT_INLINE, Node, NodeValue, adjacent_text_merger};
use crate::parser::InlineParserContext;
use crate::parser::inline::{InlineParserInterface, InlineParserMatch};
use crate::renderer::{ChildNodeRendererInterface, NodeRendererInterface};
use crate::util::html_element::Html;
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

        environment.add_inline_parser(Rc::new(EmailAutolinkParser::new(true)), 0)?;
        environment.add_inline_parser(
            Rc::new(UrlAutolinkParser::new(
                &allowed_protocols,
                &default_protocol,
            )),
            0,
        )?;
        // Runs before other listeners, so that they only see the final links
        environment.add_event_listener(
            DOCUMENT_PARSED_EVENT,
            Rc::new(|event| {
                event
                    .downcast_mut::<DocumentParsedEvent>()
                    .map_or(Ok(()), |event| EmailAutolinkCandidateListener.invoke(event))
            }),
            2000,
        )?;
        environment.add_renderer(
            EMAIL_AUTOLINK_CANDIDATE,
            Rc::new(EmailAutolinkCandidateRenderer),
            0,
        )?;
        Ok(())
    }
}

/// `League\CommonMark\Extension\Autolink\EmailAutolinkCandidate`.
pub const EMAIL_AUTOLINK_CANDIDATE: &str =
    "League\\CommonMark\\Extension\\Autolink\\EmailAutolinkCandidate";

/// `EmailAutolinkCandidate`: temporarily marks where an address starts if it
/// should only be linked when the underscores after it close emphasis.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmailAutolinkCandidate {
    address: String,
}

impl EmailAutolinkCandidate {
    /// `new EmailAutolinkCandidate($address)`.
    pub fn new(address: impl Into<String>) -> Self {
        Self {
            address: address.into(),
        }
    }

    /// `new EmailAutolinkCandidate($address)` as a node.
    pub fn node(address: impl Into<String>) -> Node {
        Node::new(Self::new(address))
    }

    /// `getAddress()`.
    pub fn get_address(&self) -> &str {
        &self.address
    }
}

impl NodeValue for EmailAutolinkCandidate {
    fn class_chain(&self) -> &'static [&'static str] {
        &[EMAIL_AUTOLINK_CANDIDATE, ABSTRACT_INLINE]
    }

    fn properties(&self) -> Vec<(&'static str, Value)> {
        vec![("address", Value::from(self.address.as_str()))]
    }
}

/// `EmailAutolinkCandidateListener`: links the marked addresses whose
/// underscores closed emphasis, and removes the markers.
#[derive(Debug, Default, Clone, Copy)]
pub struct EmailAutolinkCandidateListener;

impl EmailAutolinkCandidateListener {
    /// `__invoke($event)`.
    ///
    /// # Errors
    ///
    /// When the tree cannot be changed.
    #[expect(clippy::unused_self, reason = "PHP's __invoke() is a method")]
    pub fn invoke(self, event: &DocumentParsedEvent) -> Result<()> {
        let mut candidates = Vec::new();
        let mut depth = 0;
        for step in event.get_document().walker() {
            let node = step.get_node();
            // The walker doesn't leave nodes without children
            if node.is_instance_of(ABSTRACT_WEB_RESOURCE) && node.has_children() {
                depth += if step.is_entering() { 1 } else { -1 };
            } else if let Some(candidate) = node.downcast::<EmailAutolinkCandidate>() {
                candidates.push((node.clone(), candidate.address.clone(), depth == 0));
            }
        }

        for (candidate, address, can_link) in candidates {
            let previous = candidate.previous().filter(Node::is::<Text>);

            // The address starts earlier if an underscore before it didn't
            // open emphasis, as in "_a \_foo@example.com_"
            let is_partial = previous
                .as_ref()
                .and_then(Node::literal)
                .is_some_and(|literal| literal.ends_with('_'));

            // Unless they closed emphasis, the underscores are still at the
            // end of the text. It can also differ if something else in the
            // address was parsed, such as a mention.
            let text = candidate.next().filter(|text| {
                text.is::<Text>() && text.literal().as_deref() == Some(address.as_str())
            });
            if can_link
                && !is_partial
                && let Some(text) = text
            {
                text.detach();
                candidate.replace_with(&EmailAutolinkParser::create_link(&address)?)?;
                continue;
            }

            candidate.detach();
            if let Some(previous) = previous {
                adjacent_text_merger::merge_with_directly_adjacent_nodes(&previous);
            }
        }

        Ok(())
    }
}

/// `EmailAutolinkCandidateRenderer`: renders nothing for a marker that is
/// still in the document, such as when a custom event dispatcher skipped the
/// listener.
#[derive(Debug, Default, Clone, Copy)]
pub struct EmailAutolinkCandidateRenderer;

impl Aware for EmailAutolinkCandidateRenderer {}

impl NodeRendererInterface for EmailAutolinkCandidateRenderer {
    fn render(
        &self,
        node: &Node,
        _child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(EMAIL_AUTOLINK_CANDIDATE, node)?;

        Ok(Some(Html::empty()))
    }
}

/// `EmailAutolinkParser`.
#[derive(Debug, Default, Clone, Copy)]
pub struct EmailAutolinkParser {
    mark_candidates: bool,
}

impl EmailAutolinkParser {
    /// `new EmailAutolinkParser($markCandidates)`: whether to mark addresses
    /// followed by underscores, so that they can be linked if those close
    /// emphasis. This requires the listener and renderer which
    /// [`AutolinkExtension`] registers.
    pub const fn new(mark_candidates: bool) -> Self {
        Self { mark_candidates }
    }

    /// `createLink($address)`.
    ///
    /// # Errors
    ///
    /// When the link's text cannot be added.
    pub fn create_link(address: &str) -> Result<Node> {
        // Only a protocol autolink can contain a colon; otherwise it's a bare address
        let url = if address.contains(':') {
            address.to_owned()
        } else {
            format!("mailto:{address}")
        };
        Link::node(url, Some(address), None)
    }

    // A local part can only start where a run of local-part characters starts, or where the previous
    // match ended (\G), so each run is scanned once rather than once per character. As in cmark-gfm, a dot
    // is only part of the domain when an alphanumeric follows it.
    //
    // Each domain label costs a step of PCRE's match limit, so a match covers at most 64 labels; any more
    // are matched separately, starting at \G right after a label character, and parse() joins them up.
    // Otherwise a long enough domain would make the regex fail for the whole paragraph.
    //
    // A candidate that parse() will reject is still matched, so that the next one starts where it ended
    // rather than inside it. The exception is one followed by another @: as in cmark-gfm, its domain is
    // then the next candidate's local part, so the match fails and is retried from the domain.
    //
    // An address whose domain ends with an underscore is only linked if that closes emphasis, so any
    // underscores before the address are matched separately, leaving them for the emphasis to open with.
    // Those followed by a dot aren't, as the dot would then match as the continuation of a domain.
    const REGEX: &str = r"(?:\G(?<=[A-Za-z0-9\-_])(?:\.[A-Za-z0-9][A-Za-z0-9\-_]*+){1,64}+|(?<![A-Za-z0-9.\-_+])_++(?=(?!\.)[A-Za-z0-9.\-_+]++@[A-Za-z0-9\-_]*+(?:\.[A-Za-z0-9][A-Za-z0-9\-_]*+){1,64}+(?<=_)(?!@|\.[A-Za-z0-9]))|(?:(?<![A-Za-z0-9])(?:mailto|xmpp):|\G|(?<![A-Za-z0-9.\-_+]))[A-Za-z0-9.\-_+]++@[A-Za-z0-9\-_]*+(?:(?:\.[A-Za-z0-9][A-Za-z0-9\-_]*+){1,64}+(?:(?<=[A-Za-z])|(?!@))|(?!@|\.[A-Za-z0-9])))";
}

/// The number of bytes at the start of `bytes` that `accept` takes
/// (`strspn()`).
fn span(bytes: &[u8], accept: impl Fn(u8) -> bool) -> usize {
    bytes.iter().take_while(|&&b| accept(b)).count()
}

const fn is_label_character(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')
}

/// The GFM spec doesn't list - and _, but cmark-gfm accepts them.
const fn is_resource_character(b: u8) -> bool {
    is_label_character(b) || matches!(b, b'@' | b'.')
}

impl Aware for EmailAutolinkParser {}

impl InlineParserInterface for EmailAutolinkParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        // Case-sensitive so that [A-Za-z] can't match non-ASCII letters such as the Kelvin sign, which
        // would make the byte length used by parse() differ from the character length
        InlineParserMatch::regex(Self::REGEX).case_sensitive()
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        let matched = inline_context.get_full_match().to_owned();
        // A match without an @ only continues the domain of an earlier match, or comes before the address.
        // Match cmark-gfm: the domain must contain a dot
        if !matched
            .split_once('@')
            .is_some_and(|(_, domain)| domain.contains('.'))
        {
            return Ok(false);
        }

        let cursor = inline_context.get_cursor();
        let rest = cursor
            .get_line()
            .get(cursor.get_byte_position()..)
            .unwrap_or_default();
        let bytes = rest.as_bytes();
        let mut end = matched.len();
        while bytes.get(end) == Some(&b'.')
            && bytes.get(end + 1).is_some_and(u8::is_ascii_alphanumeric)
        {
            end += 2 + span(&bytes[end + 2..], is_label_character);
        }

        let email = rest.get(..end).unwrap_or_default();

        // GFM extended protocol autolinks: only xmpp: may be followed by a /resource
        let resource = if email.starts_with("xmpp:") && bytes.get(end) == Some(&b'/') {
            let length = span(&bytes[end + 1..], is_resource_character);
            rest.get(end + 1..end + 1 + length)
                .unwrap_or_default()
                .trim_end_matches(['.', '-', '_'])
        } else {
            ""
        };

        // As in cmark-gfm, an address without a resource must end with an ASCII letter
        let email = if !resource.is_empty() {
            format!("{email}/{resource}")
        } else if email.ends_with(|c: char| c.is_ascii_alphabetic()) {
            email.to_owned()
        } else {
            // Underscores can be part of the domain, but not if they close emphasis (as in "_foo@example.com_"). That's
            // not known until the delimiters are processed, so EmailAutolinkCandidateListener links those.
            let trimmed = email.trim_end_matches('_').to_owned();
            if self.mark_candidates && trimmed.ends_with(|c: char| c.is_ascii_alphabetic()) {
                inline_context
                    .get_container()
                    .append_child(&EmailAutolinkCandidate::node(trimmed))?;
            }

            return Ok(false);
        };

        // The match is ASCII, so its byte length is its character length
        cursor.advance_by(i64::try_from(email.len()).unwrap_or(i64::MAX), false);
        let link = Self::create_link(&email)?;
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

/// `UrlAutolinkParser::ALLOWED_AFTER`.
const ALLOWED_AFTER: [&str; 10] = [" ", "\t", "\n", "\x0b", "\x0c", "\x0d", "*", "_", "~", "("];

// RegEx adapted from https://github.com/symfony/symfony/blob/6.3/src/Symfony/Component/Validator/Constraints/UrlValidator.php
const REGEX: &str = r#"~
        (
            # Must start with a supported scheme + auth, or "www"
            (?:
                (?:%s)://                                                                                  # protocol
                (?:(?:(?:[\_\.\pL\pN-]++|%%[0-9A-Fa-f]{2})++:)?(?:[\_\.\pL\pN-]++|%%[0-9A-Fa-f]{2})++@)?   # basic auth
            |www\.)
            (?:
                (?:
                    (?:xn--[a-z0-9-]++\.)*+xn--[a-z0-9-]++            # a domain name using punycode
                        |
                    (?:(?![^\s.:/<]*+<)[\pL\pN\pS\pM\-\_]++\.){1,127}[\pL\pN\pM]++(?:-++[\pL\pN\pM]++)*+ # a multi-level domain name, with any symbol but "<"; total length must be 253 bytes or less
                        |
                    [\pL\pN\pM\-\_]++                                 # a single-level domain name
                )\.?
                    |                                                 # or
                \d{1,3}\.\d{1,3}\.\d{1,3}\.\d{1,3}                    # an IP address
                    |                                                 # or
                \[
                    (?:(?:(?:(?:(?:(?:(?:[0-9a-f]{1,4})):){6})(?:(?:(?:(?:(?:[0-9a-f]{1,4})):(?:(?:[0-9a-f]{1,4})))|(?:(?:(?:(?:(?:25[0-5]|(?:[1-9]|1[0-9]|2[0-4])?[0-9]))\.){3}(?:(?:25[0-5]|(?:[1-9]|1[0-9]|2[0-4])?[0-9])))))))|(?:(?:::(?:(?:(?:[0-9a-f]{1,4})):){5})(?:(?:(?:(?:(?:[0-9a-f]{1,4})):(?:(?:[0-9a-f]{1,4})))|(?:(?:(?:(?:(?:25[0-5]|(?:[1-9]|1[0-9]|2[0-4])?[0-9]))\.){3}(?:(?:25[0-5]|(?:[1-9]|1[0-9]|2[0-4])?[0-9])))))))|(?:(?:(?:(?:(?:[0-9a-f]{1,4})))?::(?:(?:(?:[0-9a-f]{1,4})):){4})(?:(?:(?:(?:(?:[0-9a-f]{1,4})):(?:(?:[0-9a-f]{1,4})))|(?:(?:(?:(?:(?:25[0-5]|(?:[1-9]|1[0-9]|2[0-4])?[0-9]))\.){3}(?:(?:25[0-5]|(?:[1-9]|1[0-9]|2[0-4])?[0-9])))))))|(?:(?:(?:(?:(?:(?:[0-9a-f]{1,4})):){0,1}(?:(?:[0-9a-f]{1,4})))?::(?:(?:(?:[0-9a-f]{1,4})):){3})(?:(?:(?:(?:(?:[0-9a-f]{1,4})):(?:(?:[0-9a-f]{1,4})))|(?:(?:(?:(?:(?:25[0-5]|(?:[1-9]|1[0-9]|2[0-4])?[0-9]))\.){3}(?:(?:25[0-5]|(?:[1-9]|1[0-9]|2[0-4])?[0-9])))))))|(?:(?:(?:(?:(?:(?:[0-9a-f]{1,4})):){0,2}(?:(?:[0-9a-f]{1,4})))?::(?:(?:(?:[0-9a-f]{1,4})):){2})(?:(?:(?:(?:(?:[0-9a-f]{1,4})):(?:(?:[0-9a-f]{1,4})))|(?:(?:(?:(?:(?:25[0-5]|(?:[1-9]|1[0-9]|2[0-4])?[0-9]))\.){3}(?:(?:25[0-5]|(?:[1-9]|1[0-9]|2[0-4])?[0-9])))))))|(?:(?:(?:(?:(?:(?:[0-9a-f]{1,4})):){0,3}(?:(?:[0-9a-f]{1,4})))?::(?:(?:[0-9a-f]{1,4})):)(?:(?:(?:(?:(?:[0-9a-f]{1,4})):(?:(?:[0-9a-f]{1,4})))|(?:(?:(?:(?:(?:25[0-5]|(?:[1-9]|1[0-9]|2[0-4])?[0-9]))\.){3}(?:(?:25[0-5]|(?:[1-9]|1[0-9]|2[0-4])?[0-9])))))))|(?:(?:(?:(?:(?:(?:[0-9a-f]{1,4})):){0,4}(?:(?:[0-9a-f]{1,4})))?::)(?:(?:(?:(?:(?:[0-9a-f]{1,4})):(?:(?:[0-9a-f]{1,4})))|(?:(?:(?:(?:(?:25[0-5]|(?:[1-9]|1[0-9]|2[0-4])?[0-9]))\.){3}(?:(?:25[0-5]|(?:[1-9]|1[0-9]|2[0-4])?[0-9])))))))|(?:(?:(?:(?:(?:(?:[0-9a-f]{1,4})):){0,5}(?:(?:[0-9a-f]{1,4})))?::)(?:(?:[0-9a-f]{1,4})))|(?:(?:(?:(?:(?:(?:[0-9a-f]{1,4})):){0,6}(?:(?:[0-9a-f]{1,4})))?::))))
                \]  # an IPv6 address
            )
            (?::([0-9]++))?                                                       # a port (optional)
        )~ixuA"#;

/// The path, query and fragment, matched separately after the host is
/// validated, so a rejected host never costs a scan of a long path.
const PATH: &str =
    r"(?:/ (?:[\pL\pN\pM\x{200C}\x{200D}\-._\~!$&'()*+,;=:@/]++|%[0-9A-Fa-f]{2})*+ )?+";
const QUERY: &str =
    r"(?:\? (?:[\pL\pN\pM\x{200C}\x{200D}\-._\~!$&'\[\]()*+,;=:@/?]++|%[0-9A-Fa-f]{2})*+ )?+";
const FRAGMENT: &str =
    r"(?:\# (?:[\pL\pN\pM\x{200C}\x{200D}\-._\~!$&'()*+,;=:@/?]++|%[0-9A-Fa-f]{2})*+ )?+";

/// Used when a bracket is open. Stops at each `]` (which the group matches),
/// since scanning the whole query and then trimming it is quadratic for inputs
/// like `[ [ [ ](http://a.b/?c](http://a.b/?c](http://a.b/?c`.
const QUERY_PART: &str =
    r"(?:[\pL\pN\pM\x{200C}\x{200D}\-._\~!$&'\[()*+,;=:@/?]++|%[0-9A-Fa-f]{2})*+ (?=(\])?)";

static PATH_QUERY_FRAGMENT_REGEX: LazyLock<String> =
    LazyLock::new(|| format!("~{PATH}{QUERY}{FRAGMENT}~ixuA"));
static LINK_TEXT_REGEX: LazyLock<String> =
    LazyLock::new(|| format!(r"~{PATH}(?:\? {QUERY_PART})?+{FRAGMENT}~ixuA"));
static QUERY_CONTINUATION_REGEX: LazyLock<String> =
    LazyLock::new(|| format!(r"~\]{QUERY_PART}{FRAGMENT}~ixuA"));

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

        let quoted: Vec<String> = protocols
            .iter()
            .map(|protocol| {
                let quoted = regex::preg_quote(protocol.as_bytes(), Some(b'~'));
                String::from_utf8_lossy(&quoted).into_owned()
            })
            .collect();

        Self {
            prefixes,
            final_regex: final_regex(&quoted.join("|")),
            default_protocol: default_protocol.to_owned(),
            failed_cursor: Cell::new(None),
        }
    }

    /// The host with an optional port, and the path, query and fragment after
    /// it, or `None` when the line does not continue with a URL. `path_regex`
    /// matches the first part of the path, query and fragment.
    ///
    /// # Errors
    ///
    /// When a regex hits a limit.
    fn find_url(&self, rest: &str, valid_domain: bool, path_regex: &str) -> Result<Option<String>> {
        let Some(groups) = preg::match_at(&self.final_regex, rest, 0)? else {
            return Ok(None);
        };
        let Some((_, end)) = groups.first().copied().flatten() else {
            return Ok(None);
        };
        let has_port = groups.get(2).copied().flatten().is_some();
        let after = rest.get(end..).unwrap_or_default();

        let mut path_length = 0;
        let mut depth = 0;
        let mut regex = path_regex;
        loop {
            let after = after.get(path_length..).unwrap_or_default();
            let Some(groups) = preg::match_at(regex, after, 0)? else {
                return Ok(None);
            };
            let matched = groups
                .first()
                .copied()
                .flatten()
                .and_then(|(start, end)| after.get(start..end))
                .unwrap_or_default();
            path_length += matched.len();
            if groups.get(1).copied().flatten().is_none() {
                break;
            }

            // Keep paired brackets like filter[name] but leave the first
            // unmatched "]" for the link parser
            depth += matched.matches('[').count();
            if depth == 0 {
                break;
            }

            depth -= 1;
            regex = &*QUERY_CONTINUATION_REGEX;
        }

        // Don't link a host that the regex only partially matched (as in "http://a.b-/c"), unless it's too long to check
        // or a port follows it (like in 2.10, "http://a.b:80x" links "http://a.b:80")
        if valid_domain && path_length == 0 && !has_port && continues_host(after)? {
            return Ok(None);
        }

        let mut url = rest.get(..end + path_length).unwrap_or_default();

        // Queries can contain "[" but not "^", so don't take half of something like a footnote reference
        if rest[url.len()..].starts_with('^') {
            url = url.strip_suffix('[').unwrap_or(url);
        }

        Ok(Some(trim_trailing_delimiters(url).to_owned()))
    }
}

/// `trimTrailingDelimiters($url)`: mirrors cmark-gfm's `autolink_delim()`.
/// Trailing punctuation, unbalanced closing parens and a trailing entity-like
/// `&name;` are peeled off the end one at a time, in whatever order they
/// appear. Unlike cmark-gfm, entity names may contain digits (like
/// `&frac12;`), as the GFM spec says.
fn trim_trailing_delimiters(url: &str) -> &str {
    let mut url = url;
    let opening = url.matches('(').count();
    let mut closing = url.matches(')').count();

    while let Some(last) = url.chars().next_back() {
        let shorter = &url[..url.len() - last.len_utf8()];
        url = match last {
            ')' if closing > opening => {
                closing -= 1;
                shorter
            }
            '?' | '!' | '.' | ',' | ':' | '*' | '_' | '~' | '\'' | '"' => shorter,
            ';' => {
                let before = shorter.trim_end_matches(|c: char| c.is_ascii_alphanumeric());
                if before.len() < shorter.len() {
                    before.strip_suffix('&').unwrap_or(shorter)
                } else {
                    shorter
                }
            }
            _ => break,
        };
    }

    url
}

/// `checkDomain($line, $hostStart)`: mirrors cmark-gfm's `check_domain()`.
/// Hosts with an underscore in either of their last two labels aren't linked.
///
/// Like cmark-gfm, hosts with more than 10 dots aren't checked (`None` is
/// returned), which keeps scans from overlapping "www." prefixes linear.
/// Unlike cmark-gfm, underscores and dots at the very end of the host are
/// ignored unless a port, path, query, fragment or userinfo follows, since
/// they're trimmed anyway and are likely emphasis (as in
/// `_www.example.com_.`). Also unlike cmark-gfm, which checks byte by byte and
/// so stops partway through a multi-byte character, whole characters are
/// checked, so `http://é_a.b` isn't linked.
fn check_domain(host: &str) -> Result<Option<bool>> {
    let bytes = host.as_bytes();
    let mut dots = 0;
    let mut end = host_char_length(host)?.max(1);
    while end < bytes.len() {
        if bytes[end] == b'\\' && end + 1 < bytes.len() {
            end += 1;
        }

        match bytes[end] {
            b'.' => {
                dots += 1;
                if dots > 10 {
                    return Ok(None);
                }
                end += 1;
            }
            b'_' | b'-' => end += 1,
            _ => match host_char_length(host.get(end..).unwrap_or_default())? {
                0 => break,
                length => end += length,
            },
        }
    }

    if !continues_url(bytes.get(end..).unwrap_or_default()) {
        while end > 1 && matches!(bytes[end - 1], b'_' | b'.') {
            end -= 1;
        }
    }

    let mut last_labels = bytes
        .get(1..end)
        .unwrap_or_default()
        .rsplit(|&b| b == b'.')
        .take(2);
    Ok(Some(!last_labels.any(|label| label.contains(&b'_'))))
}

/// `continuesUrl($line, $offset)`: whether a port, path, query, fragment or
/// userinfo starts here.
fn continues_url(rest: &[u8]) -> bool {
    match rest.first() {
        Some(b':') => rest.get(1).is_some_and(u8::is_ascii_alphanumeric),
        Some(b'/' | b'?' | b'#' | b'@') => true,
        _ => false,
    }
}

/// `continuesHost($line, $offset)`: whether more of a host name follows, or
/// hyphens or underscores and then more of the URL.
fn continues_host(rest: &str) -> Result<bool> {
    let after = rest.trim_start_matches(['-', '_']);
    let Some(c) = after.chars().next() else {
        return Ok(false);
    };

    if after.len() < rest.len() && continues_url(after.as_bytes()) {
        return Ok(true);
    }

    if c.is_ascii() {
        return Ok(c.is_ascii_alphanumeric());
    }

    // isLetterOrNumber()
    preg::is_match("/[\\pL\\pN\\pM]/uA", &after[..c.len_utf8()])
}

/// `hostCharLength($line, $offset)`: the byte length of the host character
/// here (or of the whole run of them, if non-ASCII), or 0 if it's whitespace
/// or punctuation.
fn host_char_length(rest: &str) -> Result<usize> {
    let Some(c) = rest.chars().next() else {
        return Ok(0);
    };
    if c.is_ascii() {
        let is_space = matches!(c, '\t' | '\n' | '\x0c' | '\r' | ' ');
        return Ok(usize::from(!is_space && !c.is_ascii_punctuation()));
    }

    // The run holds no ASCII character, so the regex needs no more than that
    let length = rest.find(|c: char| c.is_ascii()).unwrap_or(rest.len());
    let run = preg::match_at(
        r"/[^\x00-\x7F\p{P}\x{A0}\x{1680}\x{2000}-\x{200A}\x{202F}\x{205F}\x{3000}]++/uA",
        &rest[..length],
        0,
    )?;
    Ok(run
        .and_then(|groups| groups.first().copied().flatten())
        .map_or(0, |(_, end)| end))
}

impl Aware for UrlAutolinkParser {}

impl InlineParserInterface for UrlAutolinkParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        let prefixes: Vec<&str> = self.prefixes.iter().map(String::as_str).collect();
        InlineParserMatch::one_of(&prefixes)
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        let cursor_id = inline_context.get_cursor_id();
        let is_bracket_open = inline_context
            .get_delimiter_stack()
            .get_last_bracket()
            .is_some();
        let cursor = inline_context.get_cursor();

        if self.failed_cursor.get() == Some(cursor_id) {
            return Ok(false);
        }

        // The remainder is borrowed: php2rs_compatibility_tools::regex anchors "A" at the start of the subject rather than at the
        // offset (no copy, and the regexes have no lookbehind).
        let rest = cursor
            .get_line()
            .get(cursor.get_byte_position()..)
            .unwrap_or_default();

        // The prefixes are matched case-insensitively so schemes like "HTTP://" work, but GFM only recognizes a lowercase "www."
        let is_www = rest
            .get(..4)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("www."));
        if is_www && !rest.starts_with("www.") {
            return Ok(false);
        }

        // Autolinks can only come at the beginning of a line, after whitespace, or certain delimiting characters. Like on
        // GitHub, those with a scheme can also follow any non-ASCII character, such as a no-break space or "：".
        let previous_char = cursor.peek(-1).unwrap_or("\n");
        if !ALLOWED_AFTER.contains(&previous_char) && (is_www || previous_char.is_ascii()) {
            return Ok(false);
        }

        // Like cmark-gfm, check the domain (stopping at any userinfo's "@") before the costlier regex
        let host = if is_www {
            rest
        } else {
            rest.split_once("://").map_or("", |(_, host)| host)
        };
        if host.is_empty() {
            return Ok(false);
        }

        // IPv6 literals are fully validated by the regex, but other hosts must pass GFM's domain checks
        let mut is_valid_domain = true;
        if !host.starts_with('[') {
            if !is_www && host_char_length(host)? == 0 {
                return Ok(false);
            }

            match check_domain(host)? {
                Some(false) => return Ok(false),
                Some(true) => {}
                None => is_valid_domain = false,
            }
        }

        let path_regex = if is_bracket_open {
            &*LINK_TEXT_REGEX
        } else {
            &*PATH_QUERY_FRAGMENT_REGEX
        };
        let Ok(url) = self.find_url(rest, is_valid_domain, path_regex) else {
            self.failed_cursor.set(Some(cursor_id));
            return Ok(false);
        };
        // Trimming can consume the entire host (as in "www.___"), leaving only the prefix; other hosts start with a
        // character that isn't trimmed
        let Some(url) = url.filter(|url| !is_www || url.len() > 4) else {
            return Ok(false);
        };

        cursor.advance_by(mb::strlen(&url), false);

        // Auto-prefix 'http(s)://' onto 'www' URLs
        let link = if is_www {
            Link::node(
                format!("{}://{url}", self.default_protocol),
                Some(&url),
                None,
            )?
        } else {
            Link::node(url.clone(), Some(&url), None)?
        };
        inline_context.get_container().append_child(&link)?;

        Ok(true)
    }
}
