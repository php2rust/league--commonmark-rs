//! `GithubFlavoredMarkdownExtension`: the GFM extensions together.
//!
//! Upstream: league/commonmark src/Extension/GithubFlavoredMarkdownExtension.php

#![expect(
    clippy::disallowed_types,
    reason = "extensions are shared like PHP objects by the environment"
)]

use std::rc::Rc;

use crate::environment::{Environment, ExtensionInterface};
use crate::exception::Result;
use crate::extension::autolink::AutolinkExtension;
use crate::extension::disallowed_raw_html::DisallowedRawHtmlExtension;
use crate::extension::strikethrough::StrikethroughExtension;
use crate::extension::table::TableExtension;
use crate::extension::task_list::TaskListExtension;

/// `GithubFlavoredMarkdownExtension`.
#[derive(Debug, Default, Clone, Copy)]
pub struct GithubFlavoredMarkdownExtension;

impl ExtensionInterface for GithubFlavoredMarkdownExtension {
    fn register(&self, environment: &Environment) -> Result<()> {
        environment.add_extension(Rc::new(AutolinkExtension))?;
        environment.add_extension(Rc::new(DisallowedRawHtmlExtension))?;
        environment.add_extension(Rc::new(StrikethroughExtension))?;
        environment.add_extension(Rc::new(TableExtension))?;
        environment.add_extension(Rc::new(TaskListExtension))?;
        Ok(())
    }
}
