//! `ExternalLinkExtension`: marks links to other hosts as external, with
//! `rel`, `target` and class attributes.
//!
//! Upstream: league/commonmark src/Extension/ExternalLink/ExternalLinkExtension.php src/Extension/ExternalLink/ExternalLinkProcessor.php

#![expect(
    clippy::disallowed_types,
    reason = "the processor is shared like a PHP object by the environment"
)]

use std::rc::Rc;

use php2rs_compatibility_tools::value::url::{parse_url, rawurldecode};
use php2rs_compatibility_tools::value::{Value, ops};

use crate::config::{Configuration, Expect, ReadOnlyConfiguration};
use crate::environment::{Environment, ExtensionInterface};
use crate::event::{DOCUMENT_PARSED_EVENT, DocumentParsedEvent};
use crate::exception::Result;
use crate::extension::common_mark::node::inline::Link;
use crate::node::Node;
use crate::util::{mb, preg};

/// `ExternalLinkProcessor::APPLY_NONE`.
pub const APPLY_NONE: &str = "";
/// `ExternalLinkProcessor::APPLY_ALL`.
pub const APPLY_ALL: &str = "all";
/// `ExternalLinkProcessor::APPLY_EXTERNAL`.
pub const APPLY_EXTERNAL: &str = "external";
/// `ExternalLinkProcessor::APPLY_INTERNAL`.
pub const APPLY_INTERNAL: &str = "internal";

/// `ExternalLinkExtension`.
#[derive(Debug, Default, Clone, Copy)]
pub struct ExternalLinkExtension;

impl ExtensionInterface for ExternalLinkExtension {
    fn configure_schema(&self, builder: &mut Configuration) {
        let apply_options =
            || Expect::any_of_values([APPLY_NONE, APPLY_ALL, APPLY_INTERNAL, APPLY_EXTERNAL]);

        builder.add_schema(
            "external_link",
            Expect::structure([
                ("internal_hosts", Expect::r#type("string|string[]")),
                ("open_in_new_window", Expect::bool().default(false)),
                ("html_class", Expect::string().default("")),
                ("nofollow", apply_options().default(APPLY_NONE)),
                ("noopener", apply_options().default(APPLY_EXTERNAL)),
                ("noreferrer", apply_options().default(APPLY_EXTERNAL)),
            ]),
        );
    }

    fn register(&self, environment: &Environment) -> Result<()> {
        let processor = Rc::new(ExternalLinkProcessor::new(environment.get_configuration()));
        environment.add_event_listener(
            DOCUMENT_PARSED_EVENT,
            Rc::new(move |event| {
                event
                    .downcast_mut::<DocumentParsedEvent>()
                    .map_or(Ok(()), |event| processor.invoke(event))
            }),
            -50,
        )?;
        Ok(())
    }
}

/// `ExternalLinkProcessor`.
#[derive(Debug)]
pub struct ExternalLinkProcessor {
    config: ReadOnlyConfiguration,
}

/// `(string) $value`.
fn to_string(value: &Value) -> String {
    ops::to_string(value).map_or_else(|_| String::new(), |s| s.to_string_lossy().into_owned())
}

fn is_link(node: &Node) -> bool {
    node.downcast::<Link>().is_some_and(|link| !link.is_image())
}

impl ExternalLinkProcessor {
    /// `new ExternalLinkProcessor($config)`.
    pub const fn new(config: ReadOnlyConfiguration) -> Self {
        Self { config }
    }

    /// `__invoke($e)`.
    ///
    /// # Errors
    ///
    /// When an option cannot be read.
    pub fn invoke(&self, e: &DocumentParsedEvent) -> Result<()> {
        let internal_hosts = self.config.get("external_link/internal_hosts")?;
        let open_in_new_window = self
            .config
            .get("external_link/open_in_new_window")?
            .is_truthy();
        let classes = to_string(&self.config.get("external_link/html_class")?);

        for link in e.get_document().iterator(0) {
            if !is_link(&link) {
                continue;
            }

            let url = link
                .downcast::<Link>()
                .map_or_else(String::new, |link| link.url.clone());
            let Some(host) = Self::get_host(&url) else {
                // Relative links and non-network schemes like mailto: have no host to compare
                continue;
            };

            if Self::host_matches(&host, &internal_hosts) {
                link.data_mut().set("external", Value::Bool(false))?;
                self.apply_rel_attribute(&link, false)?;
                continue;
            }

            // Host does not match our list
            self.mark_link_as_external(&link, open_in_new_window, &classes)?;
        }
        Ok(())
    }

    fn mark_link_as_external(
        &self,
        link: &Node,
        open_in_new_window: bool,
        classes: &str,
    ) -> Result<()> {
        link.data_mut().set("external", Value::Bool(true))?;
        self.apply_rel_attribute(link, true)?;

        if open_in_new_window {
            link.data_mut()
                .set("attributes/target", Value::from("_blank"))?;
        }

        if !classes.is_empty() {
            link.data_mut()
                .append("attributes/class", Value::from(classes))?;
        }
        Ok(())
    }

    fn apply_rel_attribute(&self, link: &Node, is_external: bool) -> Result<()> {
        let options = [
            ("nofollow", self.config.get("external_link/nofollow")?),
            ("noopener", self.config.get("external_link/noopener")?),
            ("noreferrer", self.config.get("external_link/noreferrer")?),
        ];

        for (r#type, option) in options {
            let option = match &option {
                Value::String(option) => option.to_string_lossy().into_owned(),
                _ => continue,
            };
            if option == APPLY_ALL
                || (is_external && option == APPLY_EXTERNAL)
                || (!is_external && option == APPLY_INTERNAL)
            {
                link.data_mut()
                    .append("attributes/rel", Value::from(r#type))?;
            }
        }

        // No rel attributes? Mark the attribute as 'false' so LinkRenderer doesn't add defaults
        if !link.data().has("attributes/rel")? {
            link.data_mut().set("attributes/rel", Value::Bool(false))?;
        }
        Ok(())
    }

    /// Determines which host a browser would navigate to, which `parse_url()` doesn't always agree with
    /// on its own (for example, it finds no host in `https:///example.com` or `///example.com`)
    fn get_host(url: &str) -> Option<String> {
        // Browsers ignore these characters, so links not created by the parser could use them to obscure the host
        let mut url: String = url
            .trim_matches(|c: char| c <= '\x20')
            .chars()
            .filter(|c| !matches!(c, '\t' | '\n' | '\r'))
            .collect();

        // For these "special" schemes (and scheme-relative URLs), browsers accept any number of slashes before the
        // host, even none, and treat "\" like "/". parse_url() needs exactly "//", so we rewrite the URL to match.
        // Without slashes ("https:example.com") a browser may instead resolve the URL relative to the current page,
        // but we can't know the page's scheme, so we assume the worst and treat it as a host.
        if let Ok(Some((matched, _))) =
            preg::find(r"~^(?:(?:https?|ftp|wss?):|(?=[/\\]{2}))~i", &url, 0)
        {
            let rest = url
                .get(matched.len()..)
                .unwrap_or_default()
                .replace('\\', "/");
            let rest = rest.trim_start_matches('/');

            // parse_url() also rejects some ports that browsers accept (like "000443"), and can mistake a colon in the
            // path for one, so we only give it the part before the path, without the port
            let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
            let host = match authority.rsplit_once(':') {
                Some((host, port)) if port.bytes().all(|b| b.is_ascii_digit()) => host,
                _ => authority,
            };
            url = format!("//{host}");
        } else if !preg::is_match("~^[a-z][a-z0-9+.-]*://~i", &url).unwrap_or(false) {
            // Other schemes only have a host after "//", but parse_url() takes "tel:112" for a host with a port
            return None;
        }

        let host = parse_url(url.as_bytes())?.host?;
        (!host.is_empty()).then(|| String::from_utf8_lossy(&host).into_owned())
    }

    /// `hostMatches($host, $compareTo)`.
    ///
    /// This method is only public so we can easily test it. DO NOT USE THIS OUTSIDE OF THIS EXTENSION!
    pub fn host_matches(host: &str, compare_to: &Value) -> bool {
        let compare_to: Vec<Value> = match compare_to {
            Value::Null => Vec::new(),
            Value::Array(values) => values.values().cloned().collect(),
            other => vec![other.clone()],
        };

        // A trailing dot denotes the DNS root, so "example.com." is the same host as "example.com"
        let host = host.trim_end_matches('.');

        // Host names are case-insensitive
        for c in &compare_to {
            let c = to_string(c);
            if c.starts_with('/') {
                // Not decoded, because the bytes of a letter like "é" could pass for a word boundary
                if preg::is_match(&format!("{c}i"), host).unwrap_or(false) {
                    return true;
                }
            } else if Self::normalize_host(&c) == Self::normalize_host(host) {
                return true;
            }
        }

        false
    }

    /// `normalizeHost($host)`: the parser percent-encodes non-ASCII characters, which browsers decode again in
    /// host names.
    fn normalize_host(host: &str) -> String {
        let decoded = rawurldecode(host.as_bytes());
        // `mb_strtolower()` gives a `?` for bytes that are not valid UTF-8
        let mut text = String::with_capacity(decoded.len());
        for chunk in decoded.utf8_chunks() {
            text.push_str(chunk.valid());
            if !chunk.invalid().is_empty() {
                text.push('?');
            }
        }
        mb::strtolower(text.trim_end_matches('.'))
    }
}
