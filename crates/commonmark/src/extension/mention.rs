//! `MentionExtension`: `@user`-style mentions that become links.
//!
//! Upstream: league/commonmark src/Extension/Mention/MentionExtension.php src/Extension/Mention/Mention.php src/Extension/Mention/MentionParser.php

#![expect(
    clippy::disallowed_types,
    reason = "inline parsers are shared like PHP objects by the environment"
)]

pub mod generator;

use std::rc::Rc;

use php2rs_compatibility_tools::value::{Key, Value, ops};

use self::generator::{
    CallbackGenerator, CallbackResult, MENTION_GENERATOR_INTERFACE, MentionCallable,
    MentionGeneratorInterface, ObjectGenerator, StringTemplateLinkGenerator,
};
use crate::config::{AnyOfItem, Configuration, Expect};
use crate::environment::{Aware, Environment, ExtensionInterface};
use crate::exception::{Error, Result};
use crate::extension::common_mark::node::inline::{ABSTRACT_WEB_RESOURCE, LINK, Link};
use crate::node::inline::Text;
use crate::node::{ABSTRACT_INLINE, Node, NodeValue};
use crate::parser::inline::{InlineParserInterface, InlineParserMatch};
use crate::parser::inline_parser_context::InlineParserContext;
use crate::util::preg;

/// `League\CommonMark\Extension\Mention\Mention`.
pub const MENTION: &str = "League\\CommonMark\\Extension\\Mention\\Mention";

/// `MentionExtension`.
#[derive(Debug, Default, Clone, Copy)]
pub struct MentionExtension;

/// `$isAValidPartialRegex`: `@preg_match('/' . $regex . '/i', '') !==
/// false`.
fn is_a_valid_partial_regex(regex: &Value) -> bool {
    let regex = ops::to_string(regex).map_or_default(|s| s.to_string_lossy().into_owned());
    preg::is_match(&format!("/{regex}/i"), "").is_ok()
}

impl ExtensionInterface for MentionExtension {
    fn configure_schema(&self, builder: &mut Configuration) {
        builder.add_schema(
            "mentions",
            Expect::array_of(Expect::structure([
                ("prefix", Expect::string().required()),
                (
                    "pattern",
                    Expect::string()
                        .assert(
                            is_a_valid_partial_regex,
                            Some(
                                "Pattern must not include starting/ending delimiters (like \"/\")",
                            ),
                        )
                        .required(),
                ),
                (
                    "generator",
                    Expect::any_of(vec![
                        AnyOfItem::Schema(Expect::r#type(MENTION_GENERATOR_INTERFACE)),
                        AnyOfItem::Schema(Expect::string()),
                        AnyOfItem::Schema(Expect::r#type("callable")),
                    ])
                    .required(),
                ),
            ])),
        );
    }

    fn register(&self, environment: &Environment) -> Result<()> {
        let Value::Array(mentions) = environment.get_configuration().get("mentions")? else {
            return Ok(());
        };
        for (name, mention) in mentions.iter() {
            let name = match name {
                Key::Int(i) => i.to_string(),
                Key::Str(s) => s.to_string_lossy().into_owned(),
            };
            let Value::Array(mention) = mention else {
                continue;
            };
            let string = |key: &str| {
                mention
                    .get(&Key::from(key))
                    .and_then(|v| ops::to_string(v).ok())
                    .map_or_default(|s| s.to_string_lossy().into_owned())
            };
            let prefix = string("prefix");
            let pattern = string("pattern");
            let generator = mention
                .get(&Key::from("generator"))
                .cloned()
                .unwrap_or_default();

            let parser = match &generator {
                Value::Object(object) if object.instance_of(MENTION_GENERATOR_INTERFACE) => {
                    MentionParser::new(
                        &name,
                        &prefix,
                        &pattern,
                        Box::new(ObjectGenerator::new(object.clone())),
                    )
                }
                Value::String(template) => MentionParser::create_with_string_template(
                    &name,
                    &prefix,
                    &pattern,
                    &template.to_string_lossy(),
                ),
                Value::Object(object) if object.downcast_ref::<MentionCallable>().is_some() => {
                    let callable = object.clone();
                    MentionParser::create_with_callback(&name, &prefix, &pattern, move |mention| {
                        callable
                            .downcast_ref::<MentionCallable>()
                            .map_or(Ok(CallbackResult::Null), |callable| callable.call(mention))
                    })
                }
                _ => {
                    return Err(Error::InvalidConfiguration(format!(
                        "The \"generator\" provided for the \"{name}\" MentionParser configuration must be a string template, callable, or an object that implements {MENTION_GENERATOR_INTERFACE}."
                    )));
                }
            };
            environment.add_inline_parser(Rc::new(parser), 0)?;
        }
        Ok(())
    }
}

/// `Mention`: a `Link` with the name of the parser that found it, its
/// prefix and identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mention {
    link: Link,
    name: String,
    prefix: String,
    identifier: String,
}

impl Mention {
    /// `new Mention($name, $prefix, $identifier, $label)`: the label is
    /// the prefix and the identifier by default.
    ///
    /// # Errors
    ///
    /// Never: a text is appended to an inline.
    pub fn node(name: &str, prefix: &str, identifier: &str, label: Option<&str>) -> Result<Node> {
        let node = Node::new(Self {
            link: Link::new("", None),
            name: name.to_owned(),
            prefix: prefix.to_owned(),
            identifier: identifier.to_owned(),
        });
        let label = label.map_or_else(|| format!("{prefix}{identifier}"), str::to_owned);
        if !label.is_empty() {
            node.append_child(&Text::node(label))?;
        }
        Ok(node)
    }

    /// The `Link` properties.
    pub const fn link(&self) -> &Link {
        &self.link
    }

    /// The `Link` properties, to change them.
    pub const fn link_mut(&mut self) -> &mut Link {
        &mut self.link
    }

    /// `getLabel()`: the literal of the first `Text` child.
    pub fn get_label(node: &Node) -> Option<String> {
        Self::find_label_node(node).and_then(|label| label.literal())
    }

    /// `getIdentifier()`.
    pub fn get_identifier(&self) -> &str {
        &self.identifier
    }

    /// `getName()`.
    pub fn get_name(&self) -> &str {
        &self.name
    }

    /// `getPrefix()`.
    pub fn get_prefix(&self) -> &str {
        &self.prefix
    }

    /// `getUrl()`.
    pub fn get_url(&self) -> &str {
        &self.link.url
    }

    /// `setUrl($url)`.
    pub fn set_url(&mut self, url: impl Into<String>) {
        self.link.url = url.into();
    }

    /// `hasUrl()`.
    pub const fn has_url(&self) -> bool {
        !self.link.url.is_empty()
    }

    /// `setLabel($label)`: sets the literal of the first `Text` child,
    /// prepending one when there is none.
    ///
    /// # Errors
    ///
    /// Never for a mention node: a text is prepended to an inline.
    pub fn set_label(node: &Node, label: &str) -> Result<()> {
        let label_node = if let Some(label_node) = Self::find_label_node(node) {
            label_node
        } else {
            let label_node = Text::node("");
            node.prepend_child(&label_node)?;
            label_node
        };

        label_node.set_literal(label);
        Ok(())
    }

    fn find_label_node(node: &Node) -> Option<Node> {
        node.children().into_iter().find(Node::is::<Text>)
    }
}

impl NodeValue for Mention {
    fn properties(&self) -> Vec<(&'static str, Value)> {
        let mut properties = vec![
            ("name", Value::from(self.name.as_str())),
            ("prefix", Value::from(self.prefix.as_str())),
            ("identifier", Value::from(self.identifier.as_str())),
        ];
        properties.extend(self.link.properties());
        properties
    }

    fn class_chain(&self) -> &'static [&'static str] {
        &[MENTION, LINK, ABSTRACT_WEB_RESOURCE, ABSTRACT_INLINE]
    }
}

/// `MentionParser`.
#[derive(Debug)]
pub struct MentionParser {
    name: String,
    prefix: String,
    identifier_pattern: String,
    mention_generator: Box<dyn MentionGeneratorInterface>,
}

impl MentionParser {
    /// `new MentionParser($name, $prefix, $identifierPattern,
    /// $mentionGenerator)`.
    pub fn new(
        name: &str,
        prefix: &str,
        identifier_pattern: &str,
        mention_generator: Box<dyn MentionGeneratorInterface>,
    ) -> Self {
        Self {
            name: name.to_owned(),
            prefix: prefix.to_owned(),
            identifier_pattern: identifier_pattern.to_owned(),
            mention_generator,
        }
    }

    /// `MentionParser::createWithStringTemplate($name, $prefix,
    /// $mentionRegex, $urlTemplate)`.
    pub fn create_with_string_template(
        name: &str,
        prefix: &str,
        mention_regex: &str,
        url_template: &str,
    ) -> Self {
        Self::new(
            name,
            prefix,
            mention_regex,
            Box::new(StringTemplateLinkGenerator::new(url_template)),
        )
    }

    /// `MentionParser::createWithCallback($name, $prefix, $mentionRegex,
    /// $callback)`.
    pub fn create_with_callback(
        name: &str,
        prefix: &str,
        mention_regex: &str,
        callback: impl Fn(&Node) -> Result<CallbackResult> + 'static,
    ) -> Self {
        Self::new(
            name,
            prefix,
            mention_regex,
            Box::new(CallbackGenerator::new(callback)),
        )
    }
}

impl Aware for MentionParser {}

impl InlineParserInterface for MentionParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        // Both definitions are case-insensitive, so they can be joined.
        InlineParserMatch::join(&[
            InlineParserMatch::string(&self.prefix),
            InlineParserMatch::regex(&self.identifier_pattern),
        ])
        .unwrap_or_else(|_| InlineParserMatch::regex(&self.identifier_pattern))
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        let cursor = inline_context.get_cursor();
        // The prefix must not have any other characters immediately prior
        if let Some(previous_char) = cursor.peek(-1)
            && preg::is_match(r"/\w/", previous_char)?
        {
            // peek() doesn't modify the cursor, so no need to restore state
            // first
            return Ok(false);
        }

        let sub_matches = inline_context.get_sub_matches();
        let prefix = sub_matches.first().cloned().unwrap_or_default();
        let identifier = sub_matches.get(1).cloned().unwrap_or_default();

        let mention = self.mention_generator.generate_mention(&Mention::node(
            &self.name,
            &prefix,
            &identifier,
            None,
        )?)?;

        let Some(mention) = mention else {
            return Ok(false);
        };

        let length = inline_context.get_full_match_length();
        inline_context.get_cursor().advance_by(length, false);
        inline_context.get_container().append_child(&mention)?;

        Ok(true)
    }
}
