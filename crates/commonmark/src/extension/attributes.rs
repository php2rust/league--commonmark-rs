//! `AttributesExtension`: `{#id .class name=value}` attribute lists on
//! blocks and inlines.
//!
//! Upstream: league/commonmark src/Extension/Attributes/AttributesExtension.php src/Extension/Attributes/Util/AttributesHelper.php src/Extension/Attributes/Node/Attributes.php src/Extension/Attributes/Node/AttributesInline.php src/Extension/Attributes/Parser/AttributesBlockStartParser.php src/Extension/Attributes/Parser/AttributesBlockContinueParser.php src/Extension/Attributes/Parser/AttributesInlineParser.php src/Extension/Attributes/Event/AttributesListener.php

#![expect(
    clippy::disallowed_types,
    reason = "parsers and listeners are shared like PHP objects by the environment"
)]

use std::rc::Rc;

use php2rs_compatibility_tools::value::{Key, PhpArray, Value, ops};

use crate::config::{Configuration, Expect};
use crate::environment::{Aware, Environment, ExtensionInterface};
use crate::event::{DOCUMENT_PARSED_EVENT, DocumentParsedEvent};
use crate::exception::Result;
use crate::extension::common_mark::node::block::{FENCED_CODE, FencedCode, ListBlock, ListItem};
use crate::extension::description_list::Description;
use crate::node::block::Paragraph;
use crate::node::{ABSTRACT_BLOCK, ABSTRACT_INLINE, Node, NodeValue, STRING_CONTAINER_INTERFACE};
use crate::parser::block::{
    BlockContinue, BlockContinueParserInterface, BlockStart, BlockStartParserInterface,
    SharedBlockContinueParser, shared,
};
use crate::parser::inline::{InlineParserInterface, InlineParserMatch};
use crate::parser::inline_parser_context::InlineParserContext;
use crate::parser::{Cursor, MarkdownParserState};
use crate::util::{mb, preg, regex_helper};

/// `League\CommonMark\Extension\Attributes\Node\Attributes`.
pub const ATTRIBUTES: &str = "League\\CommonMark\\Extension\\Attributes\\Node\\Attributes";
/// `League\CommonMark\Extension\Attributes\Node\AttributesInline`.
pub const ATTRIBUTES_INLINE: &str =
    "League\\CommonMark\\Extension\\Attributes\\Node\\AttributesInline";

/// `AttributesExtension`.
#[derive(Debug, Default, Clone, Copy)]
pub struct AttributesExtension;

impl ExtensionInterface for AttributesExtension {
    fn configure_schema(&self, builder: &mut Configuration) {
        builder.add_schema(
            "attributes",
            Expect::structure([(
                "allow",
                Expect::array_of(Expect::string()).default(PhpArray::new()),
            )]),
        );
    }

    fn register(&self, environment: &Environment) -> Result<()> {
        let configuration = environment.get_configuration();
        let allow_list = match configuration.get("attributes/allow")? {
            Value::Array(allow) => allow.values().map(to_string).collect(),
            _ => Vec::new(),
        };
        let allow_unsafe_links = configuration.get("allow_unsafe_links")?.is_truthy();
        let listener = AttributesListener::new(allow_list, allow_unsafe_links);

        environment
            .add_block_start_parser(Rc::new(AttributesBlockStartParser), 0)?
            .add_inline_parser(Rc::new(AttributesInlineParser), 0)?
            .add_event_listener(
                DOCUMENT_PARSED_EVENT,
                Rc::new(move |event| {
                    event
                        .downcast_mut::<DocumentParsedEvent>()
                        .map_or(Ok(()), |event| listener.process_document(event))
                }),
                0,
            )?;
        Ok(())
    }
}

fn to_string(value: &Value) -> String {
    ops::to_string(value).map_or_else(|_| String::new(), |s| s.to_string_lossy().into_owned())
}

/// Each token can only be split from its neighbors one way, and the
/// repeated parts are possessive, so a failed match can't backtrack
/// exponentially. An unquoted value may contain '}' only if another '}'
/// follows in the same run; the last one closes the list.
const SINGLE_ATTRIBUTE: &str = concat!(
    r#"\s*+(?:[.]-?[_a-z][^\s.}]*+|[#][^\s}]++|"#,
    "[A-Za-z_:][A-Za-z0-9:._-]*",
    r#"\s*+=\s*+(?:(?:[^"'=<>`\x00-\x20}]++|}(?=[^"'=<>`\x00-\x20}]*+}))++|'[^']*+'|"[^"]*+"))\s*+"#,
);

/// Each '{' is a potential list, so the text examined for one must be
/// bounded; otherwise a line with many of them costs quadratic time.
const MAX_ATTRIBUTE_LIST_BYTES: usize = 8192;

/// PCRE's `\s` matches the form feed that PHP's default trim charlist
/// omits, so the separators `SINGLE_ATTRIBUTE` accepts must be trimmed with
/// this list instead - otherwise that byte survives inside an attribute
/// name, where a browser reads it as a separator.
fn trim_whitespace(s: &str) -> &str {
    s.trim_matches([' ', '\t', '\n', '\r', '\0', '\x0B', '\x0C'])
}

/// Lowercase ASCII letters only, like HTML does with attribute names.
fn lowercase(name: &str) -> String {
    name.to_ascii_lowercase()
}

/// `AttributesHelper::parseAttributes($cursor)`: the attribute list at the
/// cursor (after any spaces and newline), which it then moves past; empty,
/// and the cursor unmoved, when there is none.
///
/// # Errors
///
/// When a pattern cannot run.
pub fn parse_attributes(cursor: &mut Cursor) -> Result<PhpArray> {
    let state = cursor.save_state();
    cursor.advance_to_next_non_space_or_newline();

    // Quick check to see if we might have attributes
    if cursor.get_character(None) != Some("{") {
        cursor.restore_state(state);

        return Ok(PhpArray::new());
    }

    // Match the whole list up front, so nothing is consumed unless it's
    // valid. The cursor is on the '{', so no partially-consumed tab can be
    // pending.
    let line = cursor.get_line();
    let start = cursor.get_byte_position().min(line.len());
    let mut end = (start + MAX_ATTRIBUTE_LIST_BYTES).min(line.len());
    while !line.is_char_boundary(end) {
        end -= 1;
    }
    let window = &line[start..end];
    let Some(matches) = preg::captures(&format!("/^{{:?+(?:{SINGLE_ATTRIBUTE})++}}/i"), window)?
    else {
        cursor.restore_state(state);

        return Ok(PhpArray::new());
    };

    let attribute_expression = matches.into_iter().next().flatten().unwrap_or_default();
    let length = i64::try_from(attribute_expression.chars().count()).unwrap_or(i64::MAX);
    cursor.advance_by(length, false);

    // Trim the leading '{' or '{:'; the closing '}' stays, since
    // SINGLE_ATTRIBUTE needs it to decide whether a '}' belongs to an
    // unquoted value
    let attribute_expression = attribute_expression
        .get(1..)
        .unwrap_or_default()
        .trim_start_matches(':');
    let mut attribute_cursor = Cursor::new(attribute_expression);

    let class_key = Key::from("class");
    let mut attributes = PhpArray::new();
    let add_class = |attributes: &mut PhpArray, class: &str| {
        if let Some(Value::Array(classes)) = attributes.get_mut(&class_key) {
            let _ = classes.push(Value::from(class));
        } else {
            let mut classes = PhpArray::new();
            let _ = classes.push(Value::from(class));
            attributes.insert(class_key.clone(), Value::Array(classes));
        }
    };
    loop {
        let attribute = attribute_cursor
            .match_in_place(&format!("/\\G{SINGLE_ATTRIBUTE}/i"))?
            .unwrap_or_default();
        let attribute = trim_whitespace(&attribute);
        if attribute.is_empty() || attribute == "0" {
            break;
        }

        if let Some(id) = attribute.strip_prefix('#') {
            attributes.insert("id", Value::from(id));

            continue;
        }

        if let Some(class) = attribute.strip_prefix('.') {
            add_class(&mut attributes, class);

            continue;
        }

        let (name, value) = attribute.split_once('=').unwrap_or((attribute, ""));

        // Browsers keep only the first of two names differing in case, and
        // user attributes are rendered before those added by renderers and
        // other extensions, so a mixed-case name would override them instead
        // of being merged or overridden itself
        let name = lowercase(trim_whitespace(name));

        // A bare `true` makes a boolean attribute, except where other code
        // expects a string
        if value == "true" && name != "class" && name != "id" {
            attributes.insert(name, Value::Bool(true));
            continue;
        }

        let mut value = trim_whitespace(value);
        if value.len() > 1
            && ((value.starts_with('"') && value.ends_with('"'))
                || (value.starts_with('\'') && value.ends_with('\'')))
        {
            value = trim_whitespace(&value[1..value.len() - 1]);
        }

        if name == "class" {
            for class in value.split(' ').filter(|c| !c.is_empty()) {
                add_class(&mut attributes, class);
            }
        } else {
            attributes.insert(name, Value::from(value));
        }
    }

    if let Some(class) = attributes.get(&class_key) {
        let joined = class_list(class)
            .iter()
            .map(to_string)
            .collect::<Vec<_>>()
            .join(" ");
        attributes.insert(class_key, Value::from(joined));
    }

    Ok(attributes)
}

/// `AttributesHelper::mergeAttributes($attributes1, $attributes2)`.
///
/// The `class` values of the two attribute arrays are joined, the other
/// attributes of the second array win. For a node, pass its
/// [`Node::attributes`].
pub fn merge_attributes(attributes1: &PhpArray, attributes2: &PhpArray) -> PhpArray {
    let class_key = Key::from("class");
    let mut attributes = PhpArray::new();
    let mut classes: Option<Vec<Value>> = None;
    for arg in [attributes1, attributes2] {
        let mut arg = arg.clone();
        if let Some(class) = arg.get(&class_key).filter(|value| !value.is_null()) {
            classes
                .get_or_insert_with(Vec::new)
                .extend(class_list(class));
            let _ = arg.remove(&class_key);
        }
        if classes.is_some() && !attributes.contains_key(&class_key) {
            attributes.insert(class_key.clone(), Value::Null);
        }
        array_merge(&mut attributes, &arg);
    }

    if let Some(classes) = classes {
        let joined = classes.iter().map(to_string).collect::<Vec<_>>().join(" ");
        attributes.insert(class_key, Value::from(joined));
    }

    attributes
}

/// `AttributesHelper::classList($class)`: the class names of a `class`
/// attribute value.
pub fn class_list(class: &Value) -> Vec<Value> {
    match class {
        Value::String(_) => {
            let class = to_string(class);
            mb::trim(&class)
                .split(' ')
                .filter(|name| !name.is_empty())
                .map(Value::from)
                .collect()
        }
        Value::Array(values) => values.values().cloned().collect(),
        Value::Null => Vec::new(),
        other => vec![other.clone()],
    }
}

/// `AttributesHelper::filterAttributes($attributes, $allowList, ...)`.
///
/// Drops malformed names, unsafe links (unless `allow_unsafe_links`), and
/// the attributes the allow list (or, without one, the `on*` event
/// handlers) does not allow.
///
/// # Errors
///
/// When a pattern cannot run.
pub fn filter_attributes(
    attributes: &PhpArray,
    allow_list: &[String],
    allow_unsafe_links: bool,
) -> Result<PhpArray> {
    let allowed: Vec<String> = allow_list.iter().map(|name| lowercase(name)).collect();
    let name_pattern = format!("/^{}$/i", regex_helper::PARTIAL_ATTRIBUTENAME);

    let mut kept = PhpArray::new();
    for (name, value) in attributes.iter() {
        let name_string = match name {
            Key::Int(i) => i.to_string(),
            Key::Str(s) => s.to_string_lossy().into_owned(),
        };

        // The checks below compare against literal names, and the renderer
        // emits names without escaping them, so anything that isn't a
        // well-formed attribute name would slip past both
        if !preg::is_match(&name_pattern, &name_string)? {
            continue;
        }

        let attr_name_lower = lowercase(&name_string);

        // Remove any unsafe links
        if !allow_unsafe_links
            && (attr_name_lower == "href" || attr_name_lower == "src")
            && let Value::String(link) = value
            && regex_helper::is_link_potentially_unsafe(&link.to_string_lossy())?
        {
            continue;
        }

        // No allowlist?
        if allowed.is_empty() {
            // Just remove JS event handlers
            if attr_name_lower.starts_with("on") {
                continue;
            }
        } else if !allowed.contains(&attr_name_lower) {
            continue;
        }

        kept.insert(name.clone(), value.clone());
    }

    Ok(kept)
}

/// `array_merge($into, $from)`: string keys are replaced, integer keys are
/// appended.
fn array_merge(into: &mut PhpArray, from: &PhpArray) {
    for (key, value) in from.iter() {
        match key {
            Key::Int(_) => {
                let _ = into.push(value.clone());
            }
            Key::Str(_) => into.insert(key.clone(), value.clone()),
        }
    }
}

/// The block an [`Attributes`] node applies to (`Attributes::TARGET_*`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// `TARGET_PARENT`.
    Parent = 0,
    /// `TARGET_PREVIOUS`.
    Previous = 1,
    /// `TARGET_NEXT`.
    #[default]
    Next = 2,
}

/// `Attributes`: a block of attributes for the block before, after or
/// around it.
#[derive(Debug, Clone, PartialEq)]
pub struct Attributes {
    attributes: PhpArray,
    target: Target,
}

impl Attributes {
    /// `new Attributes($attributes)`.
    pub const fn new(attributes: PhpArray) -> Self {
        Self {
            attributes,
            target: Target::Next,
        }
    }

    /// `getAttributes()`.
    pub const fn get_attributes(&self) -> &PhpArray {
        &self.attributes
    }

    /// `setAttributes($attributes)`.
    pub fn set_attributes(&mut self, attributes: PhpArray) {
        self.attributes = attributes;
    }

    /// `getTarget()`.
    pub const fn get_target(&self) -> Target {
        self.target
    }

    /// `setTarget($target)`.
    pub const fn set_target(&mut self, target: Target) {
        self.target = target;
    }
}

impl NodeValue for Attributes {
    fn properties(&self) -> Vec<(&'static str, Value)> {
        vec![
            ("attributes", Value::Array(self.attributes.clone())),
            ("target", Value::Int(self.target as i64)),
        ]
    }

    fn class_chain(&self) -> &'static [&'static str] {
        &[ATTRIBUTES, ABSTRACT_BLOCK]
    }
}

/// `AttributesInline`: attributes for the inline before it, or for its
/// block.
#[derive(Debug, Clone, PartialEq)]
pub struct AttributesInline {
    attributes: PhpArray,
    block: bool,
}

impl AttributesInline {
    /// `new AttributesInline($attributes, $block)`.
    pub const fn new(attributes: PhpArray, block: bool) -> Self {
        Self { attributes, block }
    }

    /// `getAttributes()`.
    pub const fn get_attributes(&self) -> &PhpArray {
        &self.attributes
    }

    /// `setAttributes($attributes)`.
    pub fn set_attributes(&mut self, attributes: PhpArray) {
        self.attributes = attributes;
    }

    /// `isBlock()`.
    pub const fn is_block(&self) -> bool {
        self.block
    }
}

impl NodeValue for AttributesInline {
    fn properties(&self) -> Vec<(&'static str, Value)> {
        vec![
            ("attributes", Value::Array(self.attributes.clone())),
            ("block", Value::Bool(self.block)),
        ]
    }

    fn class_chain(&self) -> &'static [&'static str] {
        &[ATTRIBUTES_INLINE, ABSTRACT_INLINE]
    }
}

/// `AttributesBlockStartParser`.
#[derive(Debug, Default, Clone, Copy)]
pub struct AttributesBlockStartParser;

impl Aware for AttributesBlockStartParser {}

impl BlockStartParserInterface for AttributesBlockStartParser {
    fn try_start(
        &self,
        cursor: &mut Cursor,
        parser_state: &MarkdownParserState,
    ) -> Result<Option<BlockStart>> {
        // This is indented code, unless it follows a paragraph line, which
        // indented code cannot interrupt
        let container = parser_state.get_active_block_parser().borrow().get_block();
        if cursor.is_indented() && !container.is::<Paragraph>() {
            return Ok(BlockStart::none());
        }

        let original_position = cursor.get_position();
        let attributes = parse_attributes(cursor)?;

        if attributes.is_empty() && original_position == cursor.get_position() {
            return Ok(BlockStart::none());
        }

        if cursor.get_next_non_space_character().is_some() {
            return Ok(BlockStart::none());
        }

        Ok(Some(
            BlockStart::of(vec![shared(AttributesBlockContinueParser::new(
                &attributes,
                container,
            ))])
            .at(cursor),
        ))
    }
}

/// `AttributesBlockContinueParser`.
#[derive(Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "the fields of PHP's AttributesBlockContinueParser"
)]
pub struct AttributesBlockContinueParser {
    block: Node,
    container: Node,
    has_subsequent_line: bool,
    attributes: PhpArray,
    classes: Vec<Value>,
    has_class: bool,
    class_first: bool,
}

impl AttributesBlockContinueParser {
    /// `new AttributesBlockContinueParser($attributes, $container)`.
    pub fn new(attributes: &PhpArray, container: Node) -> Self {
        let mut parser = Self {
            block: Node::new(Attributes::new(attributes.clone())),
            container,
            has_subsequent_line: false,
            attributes: PhpArray::new(),
            classes: Vec::new(),
            has_class: false,
            class_first: false,
        };
        parser.absorb(attributes);
        parser
    }

    fn absorb(&mut self, attributes: &PhpArray) {
        for (name, value) in attributes.iter() {
            if *name != Key::from("class") {
                self.attributes.insert(name.clone(), value.clone());
                continue;
            }

            self.classes.extend(class_list(value));

            if self.has_class {
                continue;
            }

            // Hold the spot the joined list will occupy; close_block() writes
            // the value
            self.attributes.insert("class", Value::Null);
            self.has_class = true;
        }
    }

    /// Whether these attributes directly follow the closing fence of a code
    /// block.
    ///
    /// Unlike other blocks, fenced code is closed by its own last line, so it
    /// is no longer the active block (and therefore not our container) by the
    /// time we see the attributes below it.
    fn follows_fenced_code(&self) -> bool {
        self.block.previous().is_some_and(|previous| {
            previous.is_instance_of(FENCED_CODE)
                && previous.end_line() == Some(self.block.start_line().unwrap_or(0) - 1)
        })
    }

    fn set_target(&self, target: Target) {
        if let Some(mut block) = self.block.downcast_mut::<Attributes>() {
            block.set_target(target);
        }
    }

    fn target(&self) -> Option<Target> {
        self.block
            .downcast::<Attributes>()
            .map(|block| block.get_target())
    }
}

impl BlockContinueParserInterface for AttributesBlockContinueParser {
    fn get_block(&self) -> Node {
        self.block.clone()
    }

    fn try_continue(
        &mut self,
        cursor: &mut Cursor,
        _active_block_parser: &SharedBlockContinueParser,
    ) -> Result<Option<BlockContinue>> {
        // An indented line is code, unless these attributes started right
        // after a paragraph line and may be indented too
        if !cursor.is_indented() || self.container.is::<Paragraph>() {
            cursor.advance_to_next_non_space_or_tab();

            // Does this next line also have attributes?
            let attributes = parse_attributes(cursor)?;
            cursor.advance_to_next_non_space_or_tab();
            if cursor.is_at_end() && !attributes.is_empty() {
                // It does! Merge them into what we parsed previously
                self.class_first = self.class_first || self.has_class;
                self.absorb(&attributes);

                // Tell the core parser we've consumed everything
                return Ok(Some(BlockContinue::at(cursor)));
            }
        }

        // Okay, so there are no attributes on the next line
        self.has_subsequent_line = true;

        // If this next line is blank we know we can't target the next node,
        // it must be a previous one
        if cursor.is_blank() {
            self.set_target(Target::Previous);
        }

        Ok(BlockContinue::none())
    }

    fn close_block(&mut self) -> Result<()> {
        let mut attributes = self.attributes.clone();
        if self.has_class {
            let class = Value::from(
                self.classes
                    .iter()
                    .map(to_string)
                    .collect::<Vec<_>>()
                    .join(" "),
            );
            if self.class_first {
                let _ = attributes.remove(&Key::from("class"));
                let mut first = PhpArray::new();
                first.insert("class", class);
                array_merge(&mut first, &attributes);
                attributes = first;
            } else {
                attributes.insert("class", class);
            }
        }

        if let Some(mut block) = self.block.downcast_mut::<Attributes>() {
            block.set_attributes(attributes);
        }

        // Attributes appearing at the very end of the document won't have
        // any last lines to check so we can make that determination here
        if !self.has_subsequent_line {
            self.set_target(Target::Previous);
        }

        // We know this block must apply to the "previous" block, but that
        // could be a sibling or parent, so we check the containing block to
        // see which one it might be.
        if self.target() == Some(Target::Previous)
            && self
                .block
                .parent()
                .is_some_and(|parent| parent.ptr_eq(&self.container))
            && !self.follows_fenced_code()
        {
            self.set_target(Target::Parent);
        }
        Ok(())
    }
}

/// `AttributesInlineParser`.
#[derive(Debug, Default, Clone, Copy)]
pub struct AttributesInlineParser;

impl Aware for AttributesInlineParser {}

impl InlineParserInterface for AttributesInlineParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        InlineParserMatch::string("{")
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        let cursor = inline_context.get_cursor();
        let char = cursor.peek(-1).unwrap_or_default().to_owned();

        let attributes = parse_attributes(cursor)?;
        if attributes.is_empty() {
            return Ok(false);
        }

        if char == " "
            && let Some(prev) = inline_context.get_container().last_child()
            && prev.is_instance_of(STRING_CONTAINER_INTERFACE)
        {
            let literal = prev.literal().unwrap_or_default();
            prev.set_literal(literal.trim_end_matches(' '));
        }

        if char.is_empty() {
            inline_context
                .get_cursor()
                .advance_to_next_non_space_or_newline();
        }

        let node = Node::new(AttributesInline::new(
            attributes,
            char == " " || char.is_empty(),
        ));
        inline_context.get_container().append_child(&node)?;

        Ok(true)
    }
}

/// Where the attributes go: after the target's own, or before them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Prefix,
    Suffix,
}

/// What [`AttributesListener::find_target_and_direction`] works out.
type Resolution = (Option<Node>, Option<Direction>);

/// The attributes of one target, as they accumulate.
#[derive(Debug)]
struct PendingEntry {
    node: Node,
    front: PhpArray,
    back: PhpArray,
    class_front: Vec<Value>,
    class_back: Vec<Value>,
    has_class: bool,
    unfiltered: PhpArray,
}

/// `AttributesListener`: moves the attributes of the `Attributes` and
/// `AttributesInline` nodes onto their targets, and removes those nodes.
#[derive(Debug, Clone, Default)]
pub struct AttributesListener {
    allow_list: Vec<String>,
    allow_unsafe_links: bool,
}

impl AttributesListener {
    /// `new AttributesListener($allowList, $allowUnsafeLinks)` (none and
    /// `true` by default).
    pub const fn new(allow_list: Vec<String>, allow_unsafe_links: bool) -> Self {
        Self {
            allow_list,
            allow_unsafe_links,
        }
    }

    /// `processDocument($event)`.
    ///
    /// # Errors
    ///
    /// When a pattern cannot run or the data cannot be set.
    pub fn process_document(&self, event: &DocumentParsedEvent) -> Result<()> {
        // Targets already worked out for attribute blocks we walked past; see
        // find_target_and_direction()
        let mut resolved: Vec<(Node, Resolution)> = Vec::new();

        let mut pending: Vec<PendingEntry> = Vec::new();
        for node in event.get_document().iterator(0) {
            let attributes = if let Some(block) = node.downcast::<Attributes>() {
                block.get_attributes().clone()
            } else if let Some(inline) = node.downcast::<AttributesInline>() {
                inline.get_attributes().clone()
            } else {
                continue;
            };

            let (target, direction) = Self::find_target_and_direction(&node, &mut resolved);

            if let Some(mut target) = target {
                if let Some(parent) = target.parent()
                    && parent.is::<ListItem>()
                    && parent
                        .parent()
                        .and_then(|list| list.downcast::<ListBlock>().map(|l| l.tight))
                        .unwrap_or(false)
                {
                    target = parent;
                }

                // The paragraphs of a tight description are rendered without
                // their <p> tags
                if target.is::<Paragraph>()
                    && let Some(parent) = target.parent()
                    && parent
                        .downcast::<Description>()
                        .is_some_and(|description| description.is_tight())
                {
                    target = parent;
                }

                let index = pending
                    .iter()
                    .position(|entry| entry.node.ptr_eq(&target))
                    .unwrap_or_else(|| {
                        pending.push(Self::new_pending_entry(target));
                        pending.len() - 1
                    });

                self.contribute(
                    &mut pending[index],
                    attributes,
                    direction == Some(Direction::Suffix),
                )?;
            }

            node.detach();
        }

        for entry in &pending {
            entry
                .node
                .data_mut()
                .set("attributes", Value::Array(Self::assemble(entry)))?;
        }
        Ok(())
    }

    fn new_pending_entry(target: Node) -> PendingEntry {
        let existing = target.attributes();
        let mut entry = PendingEntry {
            node: target,
            front: PhpArray::new(),
            back: PhpArray::new(),
            class_front: Vec::new(),
            class_back: Vec::new(),
            has_class: false,
            unfiltered: existing.clone(),
        };
        for (name, value) in existing.iter() {
            if *name == Key::from("class") {
                // mergeAttributes() builds the class list by appending to it,
                // so a value with no classes in it - an empty string, or an
                // empty array - never creates the key at all, and leaves the
                // target with no class rather than an empty one
                let classes = class_list(value);
                if classes.is_empty() {
                    continue;
                }

                entry.class_back = classes;
                entry.has_class = true;
            }

            entry.back.insert(name.clone(), value.clone());
        }

        entry
    }

    fn contribute(
        &self,
        entry: &mut PendingEntry,
        mut attributes: PhpArray,
        suffix: bool,
    ) -> Result<()> {
        let class_key = Key::from("class");
        let class = attributes.remove(&class_key).filter(|c| !c.is_null());

        // Keys whose value this node decides, and which therefore have yet to
        // face the filter
        let mut touched = PhpArray::new();

        if suffix {
            // mergeAttributes() rebuilds the class list before anything else,
            // so merging over an accumulator that already has one moves it
            // back to the front
            if entry.has_class {
                Self::move_to_front(entry, &class_key);
            } else if class.is_some() {
                entry.back.insert(class_key.clone(), Value::Null);
            }

            if let Some(class) = &class {
                entry.class_back.extend(class_list(class));
                entry.has_class = true;
                touched.insert(class_key.clone(), class.clone());
            }

            for (name, value) in attributes.iter() {
                // Overwriting leaves a key where it already sits, in front or
                // behind
                if entry.front.contains_key(name) {
                    entry.front.insert(name.clone(), value.clone());
                } else {
                    entry.back.insert(name.clone(), value.clone());
                }

                touched.insert(name.clone(), value.clone());
            }

            return self.filter(entry, touched);
        }

        // This node goes in front of everything accumulated so far. 'front'
        // is kept in reverse, so the keys most recently moved there are the
        // ones assemble() emits first.
        if class.is_none() && entry.has_class {
            Self::move_to_front(entry, &class_key);
        }

        let names: Vec<Key> = attributes.keys().cloned().collect();
        for name in names.iter().rev() {
            // A key this node shares with the accumulator takes its position
            // from here, but keeps the value it already had
            if entry.front.contains_key(name) || entry.back.contains_key(name) {
                Self::move_to_front(entry, name);
                continue;
            }

            let value = attributes.get(name).cloned().unwrap_or_default();
            entry.front.insert(name.clone(), value.clone());
            touched.insert(name.clone(), value);
        }

        if let Some(class) = &class {
            Self::move_to_front(entry, &class_key);
            entry
                .class_front
                .extend(class_list(class).into_iter().rev());
            entry.has_class = true;
            touched.insert(class_key, class.clone());
        }

        self.filter(entry, touched)
    }

    fn move_to_front(entry: &mut PendingEntry, name: &Key) {
        let front = entry.front.remove(name);
        let back = entry.back.remove(name);
        let value = front.or(back).unwrap_or_default();
        entry.front.insert(name.clone(), value);
    }

    fn filter(&self, entry: &mut PendingEntry, mut touched: PhpArray) -> Result<()> {
        // Whatever the target arrived with has kept its value through this
        // first merge, so it is being decided now too
        for (name, value) in entry.unfiltered.iter() {
            if touched.contains_key(name) {
                continue;
            }

            touched.insert(name.clone(), value.clone());
        }

        entry.unfiltered = PhpArray::new();

        if touched.is_empty() {
            return Ok(());
        }

        let kept = filter_attributes(&touched, &self.allow_list, self.allow_unsafe_links)?;
        for name in touched.keys() {
            if kept.contains_key(name) {
                continue;
            }

            if *name == Key::from("class") {
                entry.class_front.clear();
                entry.class_back.clear();
                entry.has_class = false;
            }

            // Forget where it sat as well as what it held, so a later node
            // contributing the same name starts it over at the back
            let _ = entry.front.remove(name);
            let _ = entry.back.remove(name);
        }
        Ok(())
    }

    fn assemble(entry: &PendingEntry) -> PhpArray {
        let mut attributes = PhpArray::new();
        let front: Vec<(&Key, &Value)> = entry.front.iter().collect();
        for (name, value) in front.into_iter().rev() {
            match name {
                Key::Int(_) => {
                    let _ = attributes.push(value.clone());
                }
                Key::Str(_) => attributes.insert(name.clone(), value.clone()),
            }
        }
        array_merge(&mut attributes, &entry.back);

        if entry.has_class {
            let classes = entry
                .class_front
                .iter()
                .rev()
                .chain(&entry.class_back)
                .map(to_string)
                .collect::<Vec<_>>()
                .join(" ");
            attributes.insert("class", Value::from(classes));
        }

        attributes
    }

    fn find_target_and_direction(
        node: &Node,
        resolved: &mut Vec<(Node, Resolution)>,
    ) -> Resolution {
        if let Some(index) = resolved.iter().position(|(n, _)| n.ptr_eq(node)) {
            // Each node is only ever resolved once, so don't keep it alive any
            // longer
            return resolved.swap_remove(index).1;
        }

        let mut target = None;
        let mut direction = None;
        let mut previous = Some(node.clone());
        let mut next = Some(node.clone());
        let mut shared_nodes: Vec<Node> = Vec::new();
        let in_fenced_code = || node.parent().is_some_and(|p| p.is::<FencedCode>());
        let is_block_inline = node
            .downcast::<AttributesInline>()
            .map(|inline| inline.is_block());
        loop {
            previous = Self::get_previous(previous.as_ref());
            next = Self::get_next(next.as_ref());

            if previous.is_none() && next.is_none() {
                if !in_fenced_code() {
                    target = node.parent();
                    direction = Some(Direction::Suffix);
                }

                break;
            }

            if let Some(is_block) = is_block_inline
                && previous.as_ref().is_none_or(|p| p.is_inline() && is_block)
            {
                // Once this condition holds it holds for every remaining
                // iteration, as walking further to the left can only ever
                // yield another inline sibling or null. No sibling can
                // therefore be chosen, so the target must be the parent;
                // continuing to walk would only re-scan the remaining
                // siblings for nothing.
                if !in_fenced_code() {
                    target = node.parent();
                    direction = Some(Direction::Suffix);
                }

                break;
            }

            if let Some(p) = previous.as_ref().filter(|p| !Self::is_attributes_node(p)) {
                target = Some(p.clone());
                direction = Some(Direction::Suffix);

                break;
            }

            if let Some(n) = next.as_ref().filter(|n| !Self::is_attributes_node(n)) {
                target = Some(n.clone());
                direction = Some(Direction::Prefix);

                break;
            }

            // Only a TARGET_NEXT block can have a sibling block to walk past,
            // so if that's what we're looking at then we are one too, which
            // means get_previous() already returned null for us and will keep
            // doing so. Neither of us can therefore pick anything up on the
            // left, and what is left of this walk is the whole of that block's
            // own walk: it must end up with the same target we do. Remember
            // that instead of re-scanning the chain once per block.
            if let Some(n) = next.as_ref().filter(|n| {
                n.downcast::<Attributes>()
                    .is_some_and(|a| a.get_target() == Target::Next)
            }) {
                shared_nodes.push(n.clone());
            }
        }

        for shared_node in shared_nodes {
            resolved.push((shared_node, (target.clone(), direction)));
        }

        (target, direction)
    }

    fn get_previous(node: Option<&Node>) -> Option<Node> {
        let node = node?;
        if let Some(target) = node.downcast::<Attributes>().map(|a| a.get_target()) {
            if target == Target::Next {
                return None;
            }

            if target == Target::Parent {
                return node.parent();
            }
        }

        node.previous()
    }

    fn get_next(node: Option<&Node>) -> Option<Node> {
        let node = node?;
        if node
            .downcast::<Attributes>()
            .is_some_and(|a| a.get_target() != Target::Next)
        {
            return None;
        }

        node.next()
    }

    fn is_attributes_node(node: &Node) -> bool {
        node.is::<Attributes>() || node.is::<AttributesInline>()
    }
}
