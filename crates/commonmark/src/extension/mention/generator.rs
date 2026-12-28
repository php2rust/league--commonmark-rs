//! What a mention becomes: a link from a URL template, or what a callable
//! or a generator object returns.
//!
//! A PHP callable is a Rust closure here. As an option of the
//! configuration (a PHP value), a closure is a [`MentionCallable`] object
//! and a generator a [`MentionGeneratorObject`].
//!
//! Upstream: league/commonmark src/Extension/Mention/Generator/MentionGeneratorInterface.php src/Extension/Mention/Generator/StringTemplateLinkGenerator.php src/Extension/Mention/Generator/CallbackGenerator.php

use std::fmt;
use std::iter::{self, Peekable};
use std::str::Chars;

use php2rs_compatibility_tools::value::{Object, PhpArray, PhpObject, Value, ops};

use super::Mention;
use crate::exception::{Error, Result};
use crate::node::Node;

/// `League\CommonMark\Extension\Mention\Generator\MentionGeneratorInterface`.
pub const MENTION_GENERATOR_INTERFACE: &str =
    "League\\CommonMark\\Extension\\Mention\\Generator\\MentionGeneratorInterface";

/// `MentionGeneratorInterface`.
pub trait MentionGeneratorInterface: fmt::Debug {
    /// `generateMention($mention)`: the inline to put in the mention's
    /// place (the [`Mention`] node itself, another inline), or `None`
    /// when the mention is not a match.
    ///
    /// # Errors
    ///
    /// `LogicException` when a callable returns something else.
    fn generate_mention(&self, mention: &Node) -> Result<Option<Node>>;
}

/// `StringTemplateLinkGenerator`: the URL is `sprintf($urlTemplate,
/// $identifier)`.
#[derive(Debug, Clone)]
pub struct StringTemplateLinkGenerator {
    url_template: String,
}

impl StringTemplateLinkGenerator {
    /// `new StringTemplateLinkGenerator($urlTemplate)`.
    pub fn new(url_template: &str) -> Self {
        Self {
            url_template: url_template.to_owned(),
        }
    }
}

impl MentionGeneratorInterface for StringTemplateLinkGenerator {
    fn generate_mention(&self, mention: &Node) -> Result<Option<Node>> {
        let mut value = mention.downcast_mut::<Mention>();
        if let Some(mention) = value.as_mut() {
            let url = sprintf(&self.url_template, mention.get_identifier())?;
            mention.set_url(url);
        }
        drop(value);

        Ok(Some(mention.clone()))
    }
}

/// What a callable of a [`CallbackGenerator`] returns (`mixed`).
#[derive(Debug, Clone)]
pub enum CallbackResult {
    /// `null`: the mention is not a match.
    Null,
    /// A node: the mention, with its URL set, or another inline.
    Node(Node),
    /// Any other PHP value (which is refused).
    Value(Value),
}

/// A callable of a [`CallbackGenerator`].
pub type MentionCallback = dyn Fn(&Node) -> Result<CallbackResult>;

/// `CallbackGenerator`.
pub struct CallbackGenerator {
    /// A callback function which sets the URL on the passed mention and
    /// returns the mention, return a new `AbstractInline` based object or
    /// null if the mention is not a match
    callback: Box<MentionCallback>,
}

impl fmt::Debug for CallbackGenerator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CallbackGenerator").finish_non_exhaustive()
    }
}

impl CallbackGenerator {
    /// `new CallbackGenerator($callback)`.
    pub fn new(callback: impl Fn(&Node) -> Result<CallbackResult> + 'static) -> Self {
        Self {
            callback: Box::new(callback),
        }
    }
}

impl MentionGeneratorInterface for CallbackGenerator {
    fn generate_mention(&self, mention: &Node) -> Result<Option<Node>> {
        match (self.callback)(mention)? {
            CallbackResult::Null => return Ok(None),
            CallbackResult::Node(result) => {
                if let Some(has_url) = result.downcast::<Mention>().map(|m| m.has_url()) {
                    if has_url {
                        return Ok(Some(mention.clone()));
                    }
                } else if result.is_inline() {
                    return Ok(Some(result));
                }
            }
            CallbackResult::Value(_) => {}
        }

        Err(Error::Logic(
            "CallbackGenerator callable must set the URL on the passed mention and return the mention, return a new AbstractInline based object or null if the mention is not a match".to_owned(),
        ))
    }
}

/// The function a [`MentionCallable`] runs.
pub type MentionCallableFn = dyn Fn(&Node) -> Result<CallbackResult> + Send + Sync;

/// A `\Closure` taking a mention, as the `generator` option holds it.
pub struct MentionCallable(Box<MentionCallableFn>);

impl MentionCallable {
    /// The closure `f`.
    pub fn new(f: impl Fn(&Node) -> Result<CallbackResult> + Send + Sync + 'static) -> Self {
        Self(Box::new(f))
    }

    /// `$callable($mention)`.
    ///
    /// # Errors
    ///
    /// What the closure returns.
    pub fn call(&self, mention: &Node) -> Result<CallbackResult> {
        (self.0)(mention)
    }
}

impl fmt::Debug for MentionCallable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Closure")
    }
}

impl PhpObject for MentionCallable {
    fn class(&self) -> &'static str {
        "Closure"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }
}

/// A `MentionGeneratorInterface` object, as the `generator` option holds
/// it (its class is reported as the interface).
#[derive(Debug)]
pub struct MentionGeneratorObject(Box<dyn MentionGeneratorInterface + Send + Sync>);

impl MentionGeneratorObject {
    /// The object of `generator`.
    pub fn new(generator: impl MentionGeneratorInterface + Send + Sync + 'static) -> Self {
        Self(Box::new(generator))
    }
}

impl PhpObject for MentionGeneratorObject {
    fn class(&self) -> &'static str {
        MENTION_GENERATOR_INTERFACE
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        class == MENTION_GENERATOR_INTERFACE
    }
}

/// The generator of a [`MentionGeneratorObject`] option.
#[derive(Debug, Clone)]
pub struct ObjectGenerator(Object);

impl ObjectGenerator {
    /// The generator of `object`.
    pub const fn new(object: Object) -> Self {
        Self(object)
    }
}

impl MentionGeneratorInterface for ObjectGenerator {
    fn generate_mention(&self, mention: &Node) -> Result<Option<Node>> {
        self.0
            .downcast_ref::<MentionGeneratorObject>()
            .map_or(Ok(None), |object| object.0.generate_mention(mention))
    }
}

/// A conversion specification of a `sprintf()` format.
#[derive(Debug, Default)]
#[expect(clippy::struct_excessive_bools, reason = "the flags of sprintf()")]
struct Spec {
    argnum: Option<usize>,
    left: bool,
    plus: bool,
    pad: char,
    width: usize,
    precision: Option<usize>,
}

fn value_error(message: &str) -> Error {
    Error::Php {
        class: "ValueError",
        message: message.to_owned(),
    }
}

fn digits(chars: &mut Peekable<Chars<'_>>) -> String {
    let mut digits = String::new();
    while let Some(&d) = chars.peek().filter(|d| d.is_ascii_digit()) {
        digits.push(d);
        chars.next();
    }
    digits
}

/// The argument number, flags, width and precision after a `%`.
fn parse_spec(chars: &mut Peekable<Chars<'_>>) -> Result<Spec> {
    let mut spec = Spec {
        pad: ' ',
        ..Spec::default()
    };

    // Argument number
    let mut leading = digits(chars);
    if !leading.is_empty() && chars.peek() == Some(&'$') {
        chars.next();
        let number: usize = leading.parse().unwrap_or(usize::MAX);
        if number == 0 {
            return Err(value_error(
                "Argument number specifier must be greater than zero and less than 2147483647",
            ));
        }
        spec.argnum = Some(number - 1);
        leading.clear();
    }

    // Flags
    if leading.is_empty() {
        loop {
            match chars.peek() {
                Some('-') => spec.left = true,
                Some('+') => spec.plus = true,
                Some('0') => spec.pad = '0',
                Some(' ') => spec.pad = ' ',
                Some('\'') => {
                    chars.next();
                    spec.pad = chars.next().unwrap_or(' ');
                    continue;
                }
                _ => break,
            }
            chars.next();
        }
    } else if let Some(rest) = leading.strip_prefix('0') {
        // Digits that were not an argument number: a `0` flag and a width
        spec.pad = '0';
        leading = rest.to_owned();
    }

    leading.push_str(&digits(chars));
    spec.width = leading.parse().unwrap_or(0);
    spec.precision = if chars.peek() == Some(&'.') {
        chars.next();
        Some(digits(chars).parse().unwrap_or(0))
    } else {
        None
    };

    Ok(spec)
}

/// `arg` converted by `specifier`, padded to the width of `spec`.
fn convert(spec: &Spec, specifier: char, arg: &str) -> Result<String> {
    let text = match specifier {
        's' => spec.precision.map_or_else(
            || arg.to_owned(),
            |precision| arg.chars().take(precision).collect(),
        ),
        'd' => {
            let number = ops::to_int(&Value::from(arg));
            if spec.plus && number >= 0 {
                format!("+{number}")
            } else {
                number.to_string()
            }
        }
        other => {
            return Err(value_error(&format!(
                "Unknown format specifier \"{other}\""
            )));
        }
    };

    let length = text.chars().count();
    if length >= spec.width {
        return Ok(text);
    }
    let padding: String = iter::repeat_n(spec.pad, spec.width - length).collect();
    Ok(if spec.left {
        text + &padding
    } else {
        padding + &text
    })
}

/// `sprintf($format, $arg)` for the conversions a URL template uses: `%s`
/// (with PHP's flags, width and precision), `%d`, `%%` and argument
/// numbers (`%1$s`).
///
/// # Errors
///
/// PHP's `ArgumentCountError` when the format needs more arguments, its
/// `ValueError` for an unknown or unsupported conversion.
fn sprintf(format: &str, arg: &str) -> Result<String> {
    let mut out = String::with_capacity(format.len() + arg.len());
    let mut chars = format.chars().peekable();
    let mut next_arg = 0;
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        if chars.peek() == Some(&'%') {
            chars.next();
            out.push('%');
            continue;
        }

        let spec = parse_spec(&mut chars)?;
        let index = spec.argnum.unwrap_or_else(|| {
            let index = next_arg;
            next_arg += 1;
            index
        });
        let Some(specifier) = chars.next() else {
            return Err(value_error("Missing format specifier at end of string"));
        };
        if index > 0 {
            return Err(Error::Php {
                class: "ArgumentCountError",
                message: format!("{} arguments are required, 2 given", index + 2),
            });
        }

        out.push_str(&convert(&spec, specifier, arg)?);
    }

    Ok(out)
}
