//! What the footnote renderer tests share.
//!
//! Upstream: none

use php2rs_league_commonmark::config::{ReadOnlyConfiguration, reader};
use php2rs_league_commonmark::environment::{Environment, ExtensionInterface};
use php2rs_league_commonmark::extension::footnote::FootnoteExtension;

use crate::support::json_array;

mod footnote_backref_renderer_test;
mod footnote_container_renderer_test;
mod footnote_ref_renderer_test;
mod footnote_renderer_test;

/// `createConfiguration($values)`: the default configuration with the
/// footnote schema, merged with `values` (JSON).
pub fn create_configuration(values: &str) -> ReadOnlyConfiguration {
    let mut config = Environment::create_default_configuration();
    FootnoteExtension.configure_schema(&mut config);
    config.merge(&json_array(values));
    reader(&config.into_shared())
}
