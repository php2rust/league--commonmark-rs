//! `FrontMatterExtension`: YAML front matter at the top of a document,
//! parsed into the document's `front_matter` data and the rendered
//! output.
//!
//! Upstream: league/commonmark src/Extension/FrontMatter/FrontMatterExtension.php src/Extension/FrontMatter/FrontMatterParserInterface.php src/Extension/FrontMatter/FrontMatterProviderInterface.php

#![expect(
    clippy::disallowed_types,
    reason = "parsers and listeners are shared like PHP objects by the extension and the environment"
)]

pub mod data;
pub mod exception;
pub mod front_matter_parser;
pub mod input;
pub mod listener;
pub mod output;

use std::fmt;
use std::rc::Rc;

use php2rs_compatibility_tools::value::Value;

use self::data::{
    FrontMatterDataParserInterface, LibYamlFrontMatterParser, SymfonyYamlFrontMatterParser,
};
pub use self::front_matter_parser::FrontMatterParser;
use self::input::MarkdownInputWithFrontMatter;
use self::listener::{FrontMatterPostRenderListener, FrontMatterPreParser};
use crate::environment::{Environment, ExtensionInterface};
use crate::event::{
    DOCUMENT_PRE_PARSED_EVENT, DOCUMENT_RENDERED_EVENT, DocumentPreParsedEvent,
    DocumentRenderedEvent,
};
use crate::exception::Result;

/// `FrontMatterParserInterface`.
pub trait FrontMatterParserInterface {
    /// `parse($markdownContent)`.
    ///
    /// # Errors
    ///
    /// `InvalidFrontMatterException` if the front matter cannot be parsed.
    fn parse(&self, markdown_content: &str) -> Result<MarkdownInputWithFrontMatter>;
}

/// `FrontMatterProviderInterface`.
pub trait FrontMatterProviderInterface {
    /// `getFrontMatter()`.
    fn get_front_matter(&self) -> Value;
}

/// `FrontMatterExtension`.
pub struct FrontMatterExtension {
    front_matter_parser: Rc<FrontMatterParser>,
}

impl fmt::Debug for FrontMatterExtension {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FrontMatterExtension")
            .field("front_matter_parser", &self.front_matter_parser)
            .finish()
    }
}

impl Default for FrontMatterExtension {
    fn default() -> Self {
        Self::new(None)
    }
}

impl FrontMatterExtension {
    /// `new FrontMatterExtension($dataParser)`: `ext-yaml` when it is
    /// loaded, else symfony/yaml, when no data parser is given.
    pub fn new(data_parser: Option<Rc<dyn FrontMatterDataParserInterface>>) -> Self {
        let data_parser = data_parser.unwrap_or_else(|| {
            LibYamlFrontMatterParser::capable().map_or_else(
                || -> Rc<dyn FrontMatterDataParserInterface> {
                    Rc::new(SymfonyYamlFrontMatterParser)
                },
                |parser| Rc::new(parser),
            )
        });
        Self {
            front_matter_parser: Rc::new(FrontMatterParser::new(data_parser)),
        }
    }

    /// `getFrontMatterParser()`.
    pub fn get_front_matter_parser(&self) -> Rc<FrontMatterParser> {
        Rc::clone(&self.front_matter_parser)
    }
}

impl ExtensionInterface for FrontMatterExtension {
    fn register(&self, environment: &Environment) -> Result<()> {
        let pre_parser = FrontMatterPreParser::new(self.get_front_matter_parser());
        environment.add_event_listener(
            DOCUMENT_PRE_PARSED_EVENT,
            Rc::new(move |event| {
                event
                    .downcast_mut::<DocumentPreParsedEvent>()
                    .map_or(Ok(()), |event| pre_parser.invoke(event))
            }),
            0,
        )?;
        environment.add_event_listener(
            DOCUMENT_RENDERED_EVENT,
            Rc::new(|event| {
                event
                    .downcast_mut::<DocumentRenderedEvent>()
                    .map_or(Ok(()), FrontMatterPostRenderListener::invoke)
            }),
            -500,
        )?;

        Ok(())
    }
}
