//! The environment of the event tests.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::environment::{Environment, EnvironmentRef};
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::share;

/// `new Environment()` with `CommonMarkCoreExtension`.
pub fn environment() -> EnvironmentRef {
    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
}
