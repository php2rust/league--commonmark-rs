//! A port of league/commonmark: Markdown to HTML with the `CommonMark`
//! core, the Table and `HeadingPermalink` extensions and the extension API.
//!
//! Upstream: none

pub mod config;
pub mod dot_access_data;
pub mod exception;
pub mod extension;
pub mod node;
pub mod normalizer;
pub mod parser;
pub mod reference;
pub mod util;
