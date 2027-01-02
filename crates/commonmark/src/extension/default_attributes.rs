//! `DefaultAttributesExtension`: attributes added to every node of a
//! class, as values or from callbacks.
//!
//! PHP callables are values here as [`Callback`] objects: a `Closure` or
//! an invokable object. A string or an array that names a callable (the
//! legacy mode) is looked up in the callables registered with
//! [`register_callable`] (`Class::method`), then in the PHP functions that
//! [`internal_function`] knows.
//!
//! Upstream: league/commonmark src/Extension/DefaultAttributes/DefaultAttributesExtension.php src/Extension/DefaultAttributes/ApplyDefaultAttributesProcessor.php

#![expect(
    clippy::disallowed_types,
    reason = "the processor is shared like a PHP object by the environment, and a callback like a PHP closure by every value that holds it"
)]

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{Key, PhpArray, PhpObject, Value};

use crate::config::{Configuration, Expect, ReadOnlyConfiguration};
use crate::environment::{Aware, Environment, ExtensionInterface};
use crate::event::{DOCUMENT_PARSED_EVENT, DocumentParsedEvent};
use crate::exception::{Error, Result};
use crate::extension::attributes::merge_attributes;
use crate::extension::heading_permalink::HEADING_PERMALINK;
use crate::extension::table_of_contents::TABLE_OF_CONTENTS;
use crate::node::Node;

/// `DefaultAttributesExtension::RESERVED_KEYS`: the keys belonging to
/// this extension's own settings rather than to a node class.
const RESERVED_KEYS: [&str; 2] = ["attributes", "strict_callables"];

/// What a callback runs: the node in, the attribute value (or `null` for
/// no change) out, or what it threw.
pub type CallbackFn = dyn Fn(&Node) -> Result<Value> + Send + Sync;

/// A PHP callable as a value: a `Closure`, or an object with
/// `__invoke()`. Copies share the function, as PHP objects are handles.
#[derive(Clone)]
pub struct Callback {
    class: String,
    invokable: bool,
    function: Arc<CallbackFn>,
}

impl fmt::Debug for Callback {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Callback")
            .field("class", &self.class)
            .finish_non_exhaustive()
    }
}

impl Callback {
    /// A `Closure`.
    pub fn closure(function: impl Fn(&Node) -> Result<Value> + Send + Sync + 'static) -> Self {
        Self {
            class: "Closure".to_owned(),
            invokable: false,
            function: Arc::new(function),
        }
    }

    /// An object of class `class` with `__invoke()`.
    pub fn invokable(
        class: &str,
        function: impl Fn(&Node) -> Result<Value> + Send + Sync + 'static,
    ) -> Self {
        Self {
            class: class.to_owned(),
            invokable: true,
            function: Arc::new(function),
        }
    }

    /// The callback as a PHP value.
    pub fn into_value(self) -> Value {
        Value::new_object(self)
    }

    /// `Closure::fromCallable($this)`: the same function as a `Closure`.
    fn to_closure(&self) -> Self {
        Self {
            class: "Closure".to_owned(),
            invokable: false,
            function: Arc::clone(&self.function),
        }
    }

    /// `$callback($node)`.
    ///
    /// # Errors
    ///
    /// What the callback threw.
    pub fn call(&self, node: &Node) -> Result<Value> {
        (self.function)(node)
    }
}

impl PhpObject for Callback {
    fn class(&self) -> &str {
        &self.class
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        // `__invoke` stands for "has an `__invoke()` method", which is
        // how nette/schema's `callable` type finds an invokable object.
        self.invokable && class == "__invoke"
    }
}

thread_local! {
    static CALLABLES: RefCell<HashMap<String, Callback>> = RefCell::new(HashMap::new());
}

/// Makes `name` (`Class::method`, case-insensitive like PHP) a callable
/// that a string or an `[class, method]` array can name.
pub fn register_callable(name: &str, callback: Callback) {
    CALLABLES.with(|callables| {
        callables
            .borrow_mut()
            .insert(name.to_ascii_lowercase(), callback);
    });
}

/// The PHP functions known here, as the callables PHP would call with a
/// node: they all throw, since none of them takes a node.
///
/// Every other PHP function name is not callable here (PHP's table of
/// functions has no equivalent).
pub fn internal_function(name: &str) -> Option<Callback> {
    let function = name.to_ascii_lowercase();
    let message: fn(&Node) -> (&'static str, String) = match function.as_str() {
        "link" => |_: &Node| {
            (
                "ArgumentCountError",
                "link() expects exactly 2 arguments, 1 given".to_owned(),
            )
        },
        "range" => |_: &Node| {
            (
                "ArgumentCountError",
                "range() expects at least 2 arguments, 1 given".to_owned(),
            )
        },
        "header" => |node: &Node| {
            (
                "TypeError",
                format!(
                    "header(): Argument #1 ($header) must be of type string, {} given",
                    node.class()
                ),
            )
        },
        _ => return None,
    };
    Some(Callback::closure(move |node| {
        let (class, message) = message(node);
        Err(Error::Php { class, message })
    }))
}

/// `is_callable($value)` for a string or an array: the callable it names.
fn named_callable(value: &Value) -> Option<Callback> {
    let name = match value {
        Value::String(name) => name.to_string_lossy().into_owned(),
        Value::Array(array) if array.len() == 2 => {
            let class = array.get(&Key::Int(0))?;
            let method = array.get(&Key::Int(1))?;
            match (class, method) {
                (Value::String(class), Value::String(method)) => {
                    format!("{}::{}", class.to_string_lossy(), method.to_string_lossy())
                }
                _ => return None,
            }
        }
        _ => return None,
    };
    let name = name.strip_prefix('\\').unwrap_or(&name).to_owned();

    CALLABLES
        .with(|callables| callables.borrow().get(&name.to_ascii_lowercase()).cloned())
        .or_else(|| internal_function(&name))
}

/// The callback of a value that is a `Closure` or an invokable object.
fn callback(value: &Value) -> Option<Callback> {
    match value {
        Value::Object(object) => object.downcast_ref::<Callback>().cloned(),
        _ => None,
    }
}

/// `array_merge($into, $from)`: string keys are replaced, integer keys are
/// appended.
fn array_merge(mut into: PhpArray, from: &PhpArray) -> PhpArray {
    let mut merged = PhpArray::new();
    for (key, value) in into.iter() {
        match key {
            Key::Int(_) => {
                let _ = merged.push(value.clone());
            }
            Key::Str(_) => merged.insert(key.clone(), value.clone()),
        }
    }
    into = merged;
    for (key, value) in from.iter() {
        match key {
            Key::Int(_) => {
                let _ = into.push(value.clone());
            }
            Key::Str(_) => into.insert(key.clone(), value.clone()),
        }
    }
    into
}

/// The `before()` normalizer of the `default_attributes` option: node
/// classes at its top level (the flat shape) move into `attributes`.
fn normalize_shape(value: Value) -> Value {
    let Value::Array(value) = value else {
        return value;
    };

    let reserved = |key: &Key| matches!(key, Key::Str(k) if RESERVED_KEYS.iter().any(|r| k.as_bytes() == r.as_bytes()));
    let mut canonical = PhpArray::new();
    let mut legacy = PhpArray::new();
    for (key, val) in value.iter() {
        if reserved(key) {
            canonical.insert(key.clone(), val.clone());
        } else {
            legacy.insert(key.clone(), val.clone());
        }
    }

    if legacy.is_empty() {
        return Value::Array(value);
    }

    // Nothing can be merged into an `attributes` which isn't an array; hand it to the schema
    // as-is so it reports the same validation error it would without the node classes present
    let attributes_key = Key::from("attributes");
    let attributes = match canonical.get(&attributes_key) {
        None | Some(Value::Null) => PhpArray::new(),
        Some(Value::Array(attributes)) => attributes.clone(),
        Some(_) => return Value::Array(canonical),
    };

    canonical.insert(
        attributes_key,
        Value::Array(array_merge(legacy, &attributes)),
    );

    // The flat shape predates this option, so it stays on the legacy callable handling
    // unless it opts in explicitly.
    let strict_callables = Key::from("strict_callables");
    if !canonical.contains_key(&strict_callables) {
        canonical.insert(strict_callables, Value::Bool(false));
    }

    Value::Array(canonical)
}

/// `DefaultAttributesExtension`.
#[derive(Debug, Default, Clone, Copy)]
pub struct DefaultAttributesExtension;

impl ExtensionInterface for DefaultAttributesExtension {
    fn configure_schema(&self, builder: &mut Configuration) {
        builder.add_schema(
            "default_attributes",
            Expect::structure([
                (
                    "attributes",
                    Expect::array_of_keyed(
                        Expect::array_of_keyed(
                            Expect::r#type("string|string[]|bool|callable"), // attribute value(s)
                            Expect::string(),                                // attribute name
                        ),
                        Expect::string(), // node FQCN
                    )
                    .default(PhpArray::new()),
                ),
                // @deprecated This option will be removed in 3.0, when only closures and invokable objects
                // will ever be treated as callbacks.
                ("strict_callables", Expect::bool().default(true)),
            ])
            .before(normalize_shape),
        );
    }

    fn register(&self, environment: &Environment) -> Result<()> {
        // Runs after the Attributes extension, whichever was added first, so
        // we can see what the author wrote
        let processor = Rc::new(ApplyDefaultAttributesProcessor::default());
        let listener = Rc::clone(&processor);
        environment.add_event_listener_on(
            DOCUMENT_PARSED_EVENT,
            Rc::new(move |event| {
                event
                    .downcast_mut::<DocumentParsedEvent>()
                    .map_or(Ok(()), |event| listener.on_document_parsed(event))
            }),
            processor.as_ref(),
            -1,
        )?;

        // Runs after the Heading Permalink (-100) and Table of Contents (-150)
        // extensions have added their nodes
        let listener = Rc::clone(&processor);
        environment.add_event_listener_on(
            DOCUMENT_PARSED_EVENT,
            Rc::new(move |event| {
                event
                    .downcast_mut::<DocumentParsedEvent>()
                    .map_or(Ok(()), |event| listener.on_nodes_generated(event))
            }),
            processor.as_ref(),
            -200,
        )?;
        Ok(())
    }
}

/// A configured attribute value, with its callback resolved.
#[derive(Debug, Clone)]
enum Resolved {
    /// A literal attribute value.
    Literal(Value),
    /// A callback.
    Callback(Callback),
    /// A string or an array that PHP also treats as a callable
    /// (`wrapCallable()`).
    Wrapped {
        class: String,
        name: String,
        value: Value,
        callback: Callback,
    },
}

/// `ApplyDefaultAttributesProcessor::GENERATED_NODES`: nodes which other
/// extensions only add to the document after the defaults were applied to its
/// content.
const GENERATED_NODES: [&str; 2] = [HEADING_PERMALINK, TABLE_OF_CONTENTS];

/// The resolved attributes of each node class.
type ResolvedMap = HashMap<String, Vec<(Key, Resolved)>>;

/// `ApplyDefaultAttributesProcessor`.
#[derive(Debug, Default)]
pub struct ApplyDefaultAttributesProcessor {
    config: RefCell<Option<ReadOnlyConfiguration>>,
    /// Configured attributes with every callback already resolved, keyed
    /// by node FQCN.
    resolved: RefCell<Option<ResolvedMap>>,
}

impl Aware for ApplyDefaultAttributesProcessor {
    fn set_configuration(&self, configuration: &ReadOnlyConfiguration) -> Result<()> {
        *self.config.borrow_mut() = Some(configuration.clone());
        Ok(())
    }
}

impl ApplyDefaultAttributesProcessor {
    /// `onDocumentParsed($event)`.
    ///
    /// # Errors
    ///
    /// When an option cannot be read, a callback throws, or (in the legacy
    /// mode) a string or array callable fails with a `TypeError`.
    pub fn on_document_parsed(&self, event: &DocumentParsedEvent) -> Result<()> {
        self.apply_attributes(event.get_document(), false)
    }

    /// `onNodesGenerated($event)`: applies the defaults of the nodes that
    /// didn't exist yet in [`Self::on_document_parsed`].
    ///
    /// The lists and links in a table of contents don't get any, as defaults
    /// like a `target="_blank"` for links are meant for the ones in the
    /// content.
    ///
    /// # Errors
    ///
    /// As [`Self::on_document_parsed`].
    pub fn on_nodes_generated(&self, event: &DocumentParsedEvent) -> Result<()> {
        self.apply_attributes(event.get_document(), true)
    }

    /// `applyAttributes($document, $map)` with the configured classes that are
    /// generated nodes, or with the others.
    fn apply_attributes(&self, document: &Node, generated: bool) -> Result<()> {
        if self.resolved.borrow().is_none() {
            let resolved = self.resolve_configured_attributes()?;
            *self.resolved.borrow_mut() = Some(resolved);
        }

        let mut map = self.resolved.borrow().clone().unwrap_or_default();
        map.retain(|class, _| GENERATED_NODES.contains(&class.as_str()) == generated);

        // Don't bother iterating if no default attributes are configured
        if map.is_empty() {
            return Ok(());
        }

        for node in document.iterator(0) {
            // Check to see if any default attributes were defined
            let Some(attributes_to_apply) = map.get(node.class()).filter(|a| !a.is_empty()) else {
                continue;
            };

            let mut new_attributes = PhpArray::new();
            for (name, value) in attributes_to_apply {
                let value = match value {
                    Resolved::Literal(value) => value.clone(),
                    Resolved::Callback(callback) => callback.call(&node)?,
                    Resolved::Wrapped {
                        class,
                        name,
                        value,
                        callback,
                    } => Self::call_wrapped(class, name, value, callback, &node)?,
                };
                // Callables are allowed to return `null` indicating that no changes should be made
                if !value.is_null() {
                    new_attributes.insert(name.clone(), value);
                }
            }

            if new_attributes.is_empty() {
                continue;
            }

            // Merge these attributes into the node, keeping any values it
            // already has. Classes are combined, not replaced.
            let existing = node.attributes();
            let class = Key::from("class");
            let mut added = PhpArray::new();
            for (name, value) in new_attributes.iter() {
                if *name == class || !existing.contains_key(name) {
                    added.insert(name.clone(), value.clone());
                }
            }
            let merged = merge_attributes(&existing, &added);
            node.data_mut().set("attributes", Value::Array(merged))?;
        }
        Ok(())
    }

    fn resolve_configured_attributes(&self) -> Result<ResolvedMap> {
        let config = self.config.borrow().clone().ok_or_else(|| Error::Php {
            class: "Error",
            message: "Typed property League\\CommonMark\\Extension\\DefaultAttributes\\ApplyDefaultAttributesProcessor::$config must not be accessed before initialization".to_owned(),
        })?;
        let map = config.get("default_attributes/attributes")?;
        let strict = config
            .get("default_attributes/strict_callables")?
            .is_truthy();

        let mut resolved = HashMap::new();
        if let Value::Array(map) = map {
            for (class, attributes) in map.iter() {
                let class = String::from_utf8_lossy(&class.bytes()).into_owned();
                let Value::Array(attributes) = attributes else {
                    continue;
                };
                let entry: &mut Vec<(Key, Resolved)> = resolved.entry(class.clone()).or_default();
                for (name, value) in attributes.iter() {
                    let name_text = String::from_utf8_lossy(&name.bytes()).into_owned();
                    entry.push((
                        name.clone(),
                        Self::resolve_value(&class, &name_text, value, strict),
                    ));
                }
            }
        }

        Ok(resolved)
    }

    /// `resolveValue($class, $name, $value, $strict)`.
    fn resolve_value(class: &str, name: &str, value: &Value, strict: bool) -> Resolved {
        if let Some(callback) = callback(value)
            && !callback.invokable
        {
            return Resolved::Callback(callback);
        }

        if matches!(value, Value::String(_) | Value::Array(_)) {
            // Strings and arrays are how literal attribute values are written, and plenty of them also
            // name a real function - PHP has a global `link()`, for example
            if strict {
                return Resolved::Literal(value.clone());
            }

            let Some(callback) = named_callable(value) else {
                return Resolved::Literal(value.clone());
            };

            return Resolved::Wrapped {
                class: class.to_owned(),
                name: name.to_owned(),
                value: value.clone(),
                callback: callback.to_closure(),
            };
        }

        callback(value).map_or_else(
            || Resolved::Literal(value.clone()),
            |callback| Resolved::Callback(callback.to_closure()),
        )
    }

    /// `wrapCallable($class, $name, $value, $callback)`: invokes the
    /// callable, replacing a failure with one which names the
    /// configuration responsible.
    ///
    /// A value like `'link'` is otherwise invoked and fails deep inside whichever function it collided
    /// with, reporting an argument count the user never wrote.
    fn call_wrapped(
        class: &str,
        name: &str,
        value: &Value,
        callback: &Callback,
        node: &Node,
    ) -> Result<Value> {
        match callback.call(node) {
            Err(e) if e.class() == "TypeError" || e.class() == "ArgumentCountError" => {
                let value = match value {
                    Value::String(value) => {
                        format!("the string \"{}\"", value.to_string_lossy())
                    }
                    _ => "an array".to_owned(),
                };
                Err(Error::InvalidConfigurationCausedBy {
                    message: format!(
                        "The \"{name}\" attribute configured for {class} is {value}, which PHP also treats as a callable, so it was called with the node and failed: {}. If it was meant to be a literal attribute value instead, set \"default_attributes/strict_callables\" to true.",
                        e.message()
                    ),
                    previous: Box::new(e),
                })
            }
            result => result,
        }
    }
}
