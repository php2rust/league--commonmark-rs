//! The front matter listeners: one takes the front matter out of the
//! Markdown before parsing, the other adds it to the rendered output.
//!
//! Upstream: league/commonmark src/Extension/FrontMatter/Listener/FrontMatterPostRenderListener.php src/Extension/FrontMatter/Listener/FrontMatterPreParser.php

#![expect(
    clippy::disallowed_types,
    reason = "the parser is shared like a PHP object by the extension and the listener"
)]

use std::fmt;
use std::rc::Rc;

use php2rs_compatibility_tools::value::Value;

use super::output::RenderedContentWithFrontMatter;
use super::{FrontMatterParserInterface, FrontMatterProviderInterface};
use crate::event::{DocumentPreParsedEvent, DocumentRenderedEvent};
use crate::exception::Result;

/// `FrontMatterPostRenderListener`.
#[derive(Debug, Default, Clone, Copy)]
pub struct FrontMatterPostRenderListener;

impl FrontMatterPostRenderListener {
    /// `__invoke($event)`.
    ///
    /// # Errors
    ///
    /// When the document data cannot be read.
    pub fn invoke(event: &mut DocumentRenderedEvent) -> Result<()> {
        let document = event.get_output().get_document().clone();
        let front_matter = document.data().get_or("front_matter", Value::Null)?;
        if front_matter.is_null() {
            return Ok(());
        }

        let content = event.get_output().get_content().to_owned();
        event.replace_output(
            RenderedContentWithFrontMatter::new(document, content, front_matter).into(),
        );

        Ok(())
    }
}

/// `FrontMatterPreParser`.
pub struct FrontMatterPreParser {
    parser: Rc<dyn FrontMatterParserInterface>,
}

impl fmt::Debug for FrontMatterPreParser {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FrontMatterPreParser")
            .finish_non_exhaustive()
    }
}

impl FrontMatterPreParser {
    /// `new FrontMatterPreParser($parser)`.
    pub fn new(parser: Rc<dyn FrontMatterParserInterface>) -> Self {
        Self { parser }
    }

    /// `__invoke($event)`.
    ///
    /// # Errors
    ///
    /// `InvalidFrontMatterException` if the front matter cannot be parsed.
    pub fn invoke(&self, event: &mut DocumentPreParsedEvent) -> Result<()> {
        let content = event.get_markdown().get_content().to_owned();

        let parsed = self.parser.parse(&content)?;

        event
            .get_document()
            .data_mut()
            .set("front_matter", parsed.get_front_matter())?;
        event.replace_markdown(parsed.into());

        Ok(())
    }
}
