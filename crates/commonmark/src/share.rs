//! `share()`: a component shared like a PHP object.
//!
//! Upstream: none

#![expect(
    clippy::disallowed_types,
    reason = "components are shared like PHP objects; callers need not name Rc"
)]

use std::rc::Rc;

/// Shares `value` like a PHP object, for the `add*()` calls of an
/// [`Environment`](crate::environment::Environment)
/// (`$environment->addRenderer(..., new X())`).
pub fn share<T>(value: T) -> Rc<T> {
    Rc::new(value)
}
