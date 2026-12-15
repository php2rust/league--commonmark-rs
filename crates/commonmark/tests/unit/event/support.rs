//! The environment of the event tests.
//!
//! Upstream: none

use commonmark::environment::{Environment, EnvironmentRef};
use commonmark::extension::common_mark::CommonMarkCoreExtension;
use commonmark::share;
use php_value::PhpArray;

/// `new Environment()` with `CommonMarkCoreExtension`.
pub fn environment() -> EnvironmentRef {
    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
}
