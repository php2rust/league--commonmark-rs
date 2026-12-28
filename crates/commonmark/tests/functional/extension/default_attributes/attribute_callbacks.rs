//! `AttributeCallbacks`: the callbacks the default attributes tests
//! configure.
//!
//! Upstream: league/commonmark tests/functional/Extension/DefaultAttributes/AttributeCallbacks.php

use php2rs_compatibility_tools::value::Value;
use php2rs_league_commonmark::exception::{Error, Result};
use php2rs_league_commonmark::extension::default_attributes::{Callback, register_callable};
use php2rs_league_commonmark::node::Node;

/// `AttributeCallbacks::class`.
pub const CLASS: &str =
    "League\\CommonMark\\Tests\\Functional\\Extension\\DefaultAttributes\\AttributeCallbacks";

/// `AttributeCallbacks::cssClass($node)`.
fn css_class(_node: &Node) -> Value {
    Value::from("from-static-method")
}

/// `AttributeCallbacks::stringContainerClass($node)`: typed against an
/// interface rather than against `Node` itself.
fn string_container_class(node: &Node) -> Result<Value> {
    if !node.is_string_container() {
        return Err(Error::Php {
            class: "TypeError",
            message: format!(
                "{CLASS}::stringContainerClass(): Argument #1 ($node) must be of type League\\CommonMark\\Node\\StringContainerInterface, {} given",
                node.class()
            ),
        });
    }
    Ok(Value::from("from-interface-typed"))
}

/// Makes the static methods callables, as PHP's autoloader would.
pub fn register() {
    register_callable(
        &format!("{CLASS}::cssClass"),
        Callback::closure(|node| Ok(css_class(node))),
    );
    register_callable(
        &format!("{CLASS}::stringContainerClass"),
        Callback::closure(string_container_class),
    );
}

/// `Closure::fromCallable([AttributeCallbacks::class, 'cssClass'])`.
pub fn css_class_closure() -> Value {
    Callback::closure(|node| Ok(css_class(node))).into_value()
}

/// `new AttributeCallbacks()`: an invokable object.
pub fn invokable() -> Value {
    Callback::invokable(CLASS, |_node| Ok(Value::from("from-invokable"))).into_value()
}
