//! `EmbedExtension`: a URL alone on a line becomes the embed code an
//! oEmbed adapter finds for it.
//!
//! The adapter is an [`EmbedAdapterInterface`]; as the `embed/adapter`
//! option (a PHP value) it is an [`EmbedAdapterObject`].
//! [`OscaroteroEmbedAdapter`] is the adapter for an embed library.
//!
//! Upstream: league/commonmark src/Extension/Embed/EmbedExtension.php src/Extension/Embed/Embed.php src/Extension/Embed/EmbedAdapterInterface.php src/Extension/Embed/DomainFilteringAdapter.php src/Extension/Embed/LimitingAdapter.php src/Extension/Embed/EmbedParser.php src/Extension/Embed/EmbedStartParser.php src/Extension/Embed/EmbedProcessor.php src/Extension/Embed/EmbedRenderer.php

#![expect(
    clippy::disallowed_types,
    reason = "adapters, parsers and renderers are shared like PHP objects by the environment"
)]

mod oscarotero_embed_adapter;

use std::fmt;
use std::rc::Rc;

use php2rs_compatibility_tools::value::url::parse_url;
use php2rs_compatibility_tools::value::{Object, PhpArray, PhpObject, Value, ops};

pub use self::oscarotero_embed_adapter::{EmbedLibrary, OscaroteroEmbedAdapter};
use crate::config::{AnyOfItem, Configuration, Expect};
use crate::environment::{Aware, Environment, ExtensionInterface};
use crate::event::{DOCUMENT_PARSED_EVENT, DocumentParsedEvent};
use crate::exception::{Error, Result};
use crate::extension::common_mark::node::inline::Link;
use crate::node::block::{Document, Paragraph};
use crate::node::inline::Text;
use crate::node::{ABSTRACT_BLOCK, Node, NodeValue};
use crate::parser::block::{
    BlockContinue, BlockContinueParserInterface, BlockStart, BlockStartParserInterface,
    SharedBlockContinueParser, shared,
};
use crate::parser::{Cursor, MarkdownParserState};
use crate::renderer::{ChildNodeRendererInterface, NodeRendererInterface};
use crate::util::html_element::Html;
use crate::util::link_parser_helper;

/// `League\CommonMark\Extension\Embed\Embed`.
pub const EMBED: &str = "League\\CommonMark\\Extension\\Embed\\Embed";
/// `League\CommonMark\Extension\Embed\EmbedAdapterInterface`.
pub const EMBED_ADAPTER_INTERFACE: &str =
    "League\\CommonMark\\Extension\\Embed\\EmbedAdapterInterface";

/// `EmbedProcessor::FALLBACK_REMOVE`.
pub const FALLBACK_REMOVE: &str = "remove";
/// `EmbedProcessor::FALLBACK_LINK`.
pub const FALLBACK_LINK: &str = "link";

/// `EmbedExtension::DEFAULT_MAX_EMBEDS`.
const DEFAULT_MAX_EMBEDS: i64 = 20;

/// `EmbedExtension`.
#[derive(Debug, Default, Clone, Copy)]
pub struct EmbedExtension;

impl ExtensionInterface for EmbedExtension {
    fn configure_schema(&self, builder: &mut Configuration) {
        builder.add_schema(
            "embed",
            Expect::structure([
                ("adapter", Expect::r#type(EMBED_ADAPTER_INTERFACE)),
                (
                    "allowed_domains",
                    Expect::array_of(Expect::string()).default(PhpArray::new()),
                ),
                (
                    "fallback",
                    Expect::any_of_values([FALLBACK_LINK, FALLBACK_REMOVE]).default(FALLBACK_LINK),
                ),
                (
                    "max_embeds",
                    Expect::any_of(vec![
                        AnyOfItem::Schema(Expect::int().min(0.0)),
                        AnyOfItem::Value(Value::Null),
                    ])
                    .default(DEFAULT_MAX_EMBEDS),
                ),
            ]),
        );
    }

    fn register(&self, environment: &Environment) -> Result<()> {
        let configuration = environment.get_configuration();
        let Value::Object(adapter) = configuration.get("embed/adapter")? else {
            return Err(Error::Php {
                class: "AssertionError",
                message: "assert($adapter instanceof EmbedAdapterInterface)".to_owned(),
            });
        };
        let mut adapter: Rc<dyn EmbedAdapterInterface> = Rc::new(ObjectAdapter(adapter));

        // Applied before the domain filter wraps the adapter, so that only
        // allowed embeds count towards the limit
        if let Value::Int(max_embeds) = configuration.get("embed/max_embeds")? {
            let max_embeds = usize::try_from(max_embeds).unwrap_or(0);
            adapter = Rc::new(LimitingAdapter::new(adapter, max_embeds));
        }

        let allowed_domains: Vec<String> = match configuration.get("embed/allowed_domains")? {
            Value::Array(domains) => domains
                .values()
                .map(|domain| {
                    ops::to_string(domain).map_or_default(|s| s.to_string_lossy().into_owned())
                })
                .collect(),
            _ => Vec::new(),
        };
        if !allowed_domains.is_empty() {
            adapter = Rc::new(DomainFilteringAdapter::new(adapter, &allowed_domains));
        }

        let fallback = ops::to_string(&configuration.get("embed/fallback")?)
            .map_or_default(|s| s.to_string_lossy().into_owned());
        let processor = EmbedProcessor::new(adapter, &fallback);

        environment
            .add_block_start_parser(Rc::new(EmbedStartParser), 300)?
            .add_event_listener(
                DOCUMENT_PARSED_EVENT,
                Rc::new(move |event| {
                    event
                        .downcast_mut::<DocumentParsedEvent>()
                        .map_or(Ok(()), |event| processor.invoke(event))
                }),
                1010,
            )?
            .add_renderer(EMBED, Rc::new(EmbedRenderer), 0)?;
        Ok(())
    }
}

/// `Embed`: a block for the URL, with its embed code once an adapter
/// found one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Embed {
    url: String,
    embed_code: Option<String>,
}

impl Embed {
    /// `new Embed($url, $embedCode)`.
    pub fn new(url: impl Into<String>, embed_code: Option<String>) -> Self {
        Self {
            url: url.into(),
            embed_code,
        }
    }

    /// `new Embed($url, $embedCode)` as a node.
    pub fn node(url: impl Into<String>, embed_code: Option<String>) -> Node {
        Node::new(Self::new(url, embed_code))
    }

    /// `getUrl()`.
    pub fn get_url(&self) -> &str {
        &self.url
    }

    /// `setUrl($url)`.
    pub fn set_url(&mut self, url: impl Into<String>) {
        self.url = url.into();
    }

    /// `getEmbedCode()`.
    pub fn get_embed_code(&self) -> Option<&str> {
        self.embed_code.as_deref()
    }

    /// `setEmbedCode($embedCode)`.
    pub fn set_embed_code(&mut self, embed_code: Option<String>) {
        self.embed_code = embed_code;
    }
}

impl NodeValue for Embed {
    fn properties(&self) -> Vec<(&'static str, Value)> {
        let mut properties = vec![("url", Value::from(self.url.as_str()))];
        if let Some(embed_code) = &self.embed_code {
            properties.push(("embedCode", Value::from(embed_code.as_str())));
        }
        properties
    }

    fn class_chain(&self) -> &'static [&'static str] {
        &[EMBED, ABSTRACT_BLOCK]
    }
}

/// The URL of an [`Embed`] node (`''` for another node).
fn url_of(embed: &Node) -> String {
    embed
        .downcast::<Embed>()
        .map_or_else(String::new, |embed| embed.url.clone())
}

/// The embed code of an [`Embed`] node.
fn embed_code_of(embed: &Node) -> Option<String> {
    embed
        .downcast::<Embed>()
        .and_then(|embed| embed.embed_code.clone())
}

/// `EmbedAdapterInterface`: a service which updates the embed code(s) for
/// the given array of embeds.
///
/// Embeds which cannot be fetched should be left without an embed code, so
/// that the configured fallback is used for them.
pub trait EmbedAdapterInterface: fmt::Debug {
    /// `updateEmbeds($embeds)`: sets the embed code of each [`Embed`]
    /// node it finds one for.
    ///
    /// # Errors
    ///
    /// What the service fails with.
    fn update_embeds(&self, embeds: &[Node]) -> Result<()>;
}

/// An `EmbedAdapterInterface` object, as the `embed/adapter` option holds
/// it (its class is reported as the interface).
#[derive(Debug)]
pub struct EmbedAdapterObject(Box<dyn EmbedAdapterInterface + Send + Sync>);

impl EmbedAdapterObject {
    /// The object of `adapter`.
    pub fn new(adapter: impl EmbedAdapterInterface + Send + Sync + 'static) -> Self {
        Self(Box::new(adapter))
    }
}

impl PhpObject for EmbedAdapterObject {
    fn class(&self) -> &'static str {
        EMBED_ADAPTER_INTERFACE
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        class == EMBED_ADAPTER_INTERFACE
    }
}

/// The adapter of an [`EmbedAdapterObject`] option.
#[derive(Debug)]
struct ObjectAdapter(Object);

impl EmbedAdapterInterface for ObjectAdapter {
    fn update_embeds(&self, embeds: &[Node]) -> Result<()> {
        self.0
            .downcast_ref::<EmbedAdapterObject>()
            .map_or(Ok(()), |object| object.0.update_embeds(embeds))
    }
}

/// `DomainFilteringAdapter`: passes on only the embeds of the allowed
/// domains and their subdomains.
#[derive(Debug)]
pub struct DomainFilteringAdapter {
    decorated: Rc<dyn EmbedAdapterInterface>,
    allowed_domains: Vec<String>,
}

impl DomainFilteringAdapter {
    /// `new DomainFilteringAdapter($decorated, $allowedDomains)`.
    pub fn new(decorated: Rc<dyn EmbedAdapterInterface>, allowed_domains: &[String]) -> Self {
        Self {
            decorated,
            allowed_domains: allowed_domains
                .iter()
                .map(|domain| domain.to_ascii_lowercase())
                .collect(),
        }
    }

    fn is_allowed(&self, embed: &Node) -> bool {
        let mut url = url_of(embed).into_bytes();
        let scheme = parse_url(&url).and_then(|parsed| parsed.scheme);
        match scheme {
            // Bare domain (no scheme) - assume https:// so parse_url can
            // extract the host
            None => url = [b"https://".as_slice(), &url].concat(),
            Some(scheme) => {
                let scheme = scheme.to_ascii_lowercase();
                if scheme != b"http" && scheme != b"https" {
                    return false;
                }
            }
        }

        let host = parse_url(&url)
            .and_then(|parsed| parsed.host)
            .unwrap_or_default();
        let mut host = host.to_ascii_lowercase();
        while host.last() == Some(&b'.') {
            host.pop();
        }

        self.allowed_domains.iter().any(|domain| {
            let domain = domain.as_bytes();
            host == domain
                || (host.len() > domain.len()
                    && host.ends_with(domain)
                    && host[host.len() - domain.len() - 1] == b'.')
        })
    }
}

impl EmbedAdapterInterface for DomainFilteringAdapter {
    fn update_embeds(&self, embeds: &[Node]) -> Result<()> {
        let allowed: Vec<Node> = embeds
            .iter()
            .filter(|embed| self.is_allowed(embed))
            .cloned()
            .collect();
        self.decorated.update_embeds(&allowed)
    }
}

/// `LimitingAdapter`: passes only the first few embeds of a document to the
/// decorated adapter, leaving the rest without any embed code.
#[derive(Debug)]
pub struct LimitingAdapter {
    decorated: Rc<dyn EmbedAdapterInterface>,
    max_embeds: usize,
}

impl LimitingAdapter {
    /// `new LimitingAdapter($decorated, $maxEmbeds)`.
    pub fn new(decorated: Rc<dyn EmbedAdapterInterface>, max_embeds: usize) -> Self {
        Self {
            decorated,
            max_embeds,
        }
    }
}

impl EmbedAdapterInterface for LimitingAdapter {
    fn update_embeds(&self, embeds: &[Node]) -> Result<()> {
        self.decorated
            .update_embeds(&embeds[..embeds.len().min(self.max_embeds)])
    }
}

/// `EmbedParser`.
#[derive(Debug)]
pub struct EmbedParser {
    embed: Node,
}

impl EmbedParser {
    /// `new EmbedParser($url)`.
    pub fn new(url: &str) -> Self {
        Self {
            embed: Embed::node(url, None),
        }
    }
}

impl BlockContinueParserInterface for EmbedParser {
    fn get_block(&self) -> Node {
        self.embed.clone()
    }

    fn is_container(&self) -> bool {
        false
    }

    fn can_have_lazy_continuation_lines(&self) -> bool {
        false
    }

    fn can_contain(&self, _child_block: &Node) -> bool {
        false
    }

    fn try_continue(
        &mut self,
        _cursor: &mut Cursor,
        _active_block_parser: &SharedBlockContinueParser,
    ) -> Result<Option<BlockContinue>> {
        Ok(BlockContinue::none())
    }
}

/// `EmbedStartParser`.
#[derive(Debug, Default, Clone, Copy)]
pub struct EmbedStartParser;

impl Aware for EmbedStartParser {}

impl BlockStartParserInterface for EmbedStartParser {
    fn try_start(
        &self,
        cursor: &mut Cursor,
        parser_state: &MarkdownParserState,
    ) -> Result<Option<BlockStart>> {
        if cursor.is_indented() {
            return Ok(BlockStart::none());
        }

        // Embeds can't interrupt a paragraph
        let container = parser_state.get_last_matched_block_parser().borrow();
        if !container.is_container()
            || parser_state
                .get_active_block_parser()
                .borrow()
                .can_have_lazy_continuation_lines()
        {
            return Ok(BlockStart::none());
        }

        // 0-3 leading spaces are okay
        cursor.advance_to_next_non_space_or_tab();

        // The line must begin with "https://"
        if !cursor.get_remainder().starts_with("https://") {
            return Ok(BlockStart::none());
        }

        // A valid link must be found next
        let Some(dest) = link_parser_helper::parse_link_destination(cursor)? else {
            return Ok(BlockStart::none());
        };

        // Skip any trailing whitespace
        cursor.advance_to_next_non_space_or_tab();

        // We must be at the end of the line; otherwise, this link was not by
        // itself
        if !cursor.is_at_end() {
            return Ok(BlockStart::none());
        }

        // Only a URL directly in the document is embedded; any other is left to
        // be parsed as a normal paragraph. Lists match every line but can't
        // contain paragraphs, in which case the line belongs to the list's
        // parent.
        let block = container.get_block();
        let parent = if container.can_contain(&Node::new(Paragraph::default())) {
            Some(block)
        } else {
            block.parent()
        };
        if !parent.is_some_and(|parent| parent.is::<Document>()) {
            return Ok(BlockStart::none());
        }

        Ok(Some(
            BlockStart::of(vec![shared(EmbedParser::new(&dest))]).at(cursor),
        ))
    }
}

/// `EmbedProcessor`: asks the adapter for the embed codes, and replaces
/// the embeds it finds none for.
#[derive(Debug)]
pub struct EmbedProcessor {
    adapter: Rc<dyn EmbedAdapterInterface>,
    fallback: String,
}

impl EmbedProcessor {
    /// `new EmbedProcessor($adapter, $fallback)` (the fallback is
    /// [`FALLBACK_REMOVE`] by default).
    pub fn new(adapter: Rc<dyn EmbedAdapterInterface>, fallback: &str) -> Self {
        Self {
            adapter,
            fallback: fallback.to_owned(),
        }
    }

    /// `__invoke($event)`.
    ///
    /// # Errors
    ///
    /// What the adapter fails with, or when the tree cannot be changed.
    pub fn invoke(&self, event: &DocumentParsedEvent) -> Result<()> {
        let document = event.get_document();
        let mut embeds = Vec::new();

        for node in document.iterator(0) {
            if !node.is::<Embed>() {
                continue;
            }

            if node.parent().is_some_and(|parent| parent.ptr_eq(document)) {
                embeds.push(node);
            } else {
                let replacement = Node::new(Paragraph::default());
                replacement.append_child(&Text::node(url_of(&node)))?;
                node.replace_with(&replacement)?;
            }
        }

        if !embeds.is_empty() {
            self.adapter.update_embeds(&embeds)?;
        }

        for embed in &embeds {
            if embed_code_of(embed).is_some() {
                continue;
            }

            if self.fallback == FALLBACK_REMOVE {
                embed.detach();
            } else if self.fallback == FALLBACK_LINK {
                let url = url_of(embed);
                let paragraph = Node::new(Paragraph::default());
                paragraph.append_child(&Link::node(url.as_str(), Some(&url), None)?)?;
                embed.replace_with(&paragraph)?;
            }
        }
        Ok(())
    }
}

/// `EmbedRenderer`.
#[derive(Debug, Default, Clone, Copy)]
pub struct EmbedRenderer;

impl Aware for EmbedRenderer {}

impl NodeRendererInterface for EmbedRenderer {
    fn render(
        &self,
        node: &Node,
        _child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(EMBED, node)?;

        Ok(Some(embed_code_of(node).unwrap_or_default().into()))
    }
}
