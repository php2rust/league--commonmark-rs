//! A port of league/commonmark: Markdown to HTML with the `CommonMark`
//! core, the Table and `HeadingPermalink` extensions and the extension API.
//!
//! Upstream: none

pub mod config;
pub mod converter;
pub mod delimiter;
pub mod dot_access_data;
pub mod environment;
pub mod event;
pub mod exception;
pub mod extension;
pub mod input;
pub mod node;
pub mod normalizer;
pub mod output;
pub mod parser;
pub mod reference;
pub mod renderer;
mod share;
pub mod util;
pub mod xml;

pub use self::share::share;
