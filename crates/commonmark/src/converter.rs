//! The converters: Markdown in, rendered HTML out.
//!
//! Upstream: league/commonmark src/MarkdownConverter.php src/CommonMarkConverter.php src/GithubFlavoredMarkdownConverter.php src/ConverterInterface.php src/MarkdownConverterInterface.php

#![expect(
    clippy::disallowed_types,
    reason = "the converter shares its environment with its parser and renderer, like PHP"
)]

use std::cell::RefCell;
use std::ops::Deref;
use std::rc::Rc;

use php2rs_compatibility_tools::value::PhpArray;

use crate::environment::{Environment, EnvironmentRef};
use crate::exception::Result;
use crate::extension::common_mark::CommonMarkCoreExtension;
use crate::extension::github_flavored_markdown::GithubFlavoredMarkdownExtension;
use crate::output::RenderedContent;
use crate::parser::MarkdownParser;
use crate::renderer::{DocumentRendererInterface, HtmlRenderer};

/// `MarkdownConverter`.
#[derive(Debug)]
pub struct MarkdownConverter {
    environment: EnvironmentRef,
    markdown_parser: RefCell<MarkdownParser>,
    html_renderer: HtmlRenderer,
}

impl MarkdownConverter {
    /// `new MarkdownConverter($environment)`.
    pub fn new(environment: EnvironmentRef) -> Self {
        Self {
            markdown_parser: RefCell::new(MarkdownParser::new(Rc::clone(&environment))),
            html_renderer: HtmlRenderer::new(Rc::clone(&environment)),
            environment,
        }
    }

    /// `getEnvironment()`.
    pub const fn get_environment(&self) -> &EnvironmentRef {
        &self.environment
    }

    /// `convert($input)`: converts Markdown to HTML.
    ///
    /// # Errors
    ///
    /// `UnexpectedEncodingException` for input that is not UTF-8, or the
    /// error of a parser, a renderer or an event listener.
    pub fn convert(&self, input: impl AsRef<[u8]>) -> Result<RenderedContent> {
        let document_ast = self.markdown_parser.borrow_mut().parse(input.as_ref())?;

        self.html_renderer.render_document(&document_ast)
    }

    /// `__invoke($input)`: the same as [`MarkdownConverter::convert`].
    ///
    /// # Errors
    ///
    /// As [`MarkdownConverter::convert`].
    pub fn invoke(&self, input: impl AsRef<[u8]>) -> Result<RenderedContent> {
        self.convert(input)
    }
}

/// `CommonMarkConverter`: a converter pre-configured for CommonMark.
#[derive(Debug)]
pub struct CommonMarkConverter(MarkdownConverter);

impl CommonMarkConverter {
    /// `new CommonMarkConverter($config)`.
    ///
    /// # Errors
    ///
    /// As [`Environment::new`].
    pub fn new(config: &PhpArray) -> Result<Self> {
        let environment = Environment::new(config)?;
        environment.add_extension(Rc::new(CommonMarkCoreExtension))?;

        Ok(Self(MarkdownConverter::new(environment)))
    }

    /// `getEnvironment()`.
    pub const fn get_environment(&self) -> &EnvironmentRef {
        self.0.get_environment()
    }

    /// `convert($input)`.
    ///
    /// # Errors
    ///
    /// As [`MarkdownConverter::convert`].
    pub fn convert(&self, input: impl AsRef<[u8]>) -> Result<RenderedContent> {
        self.0.convert(input)
    }
}

impl Deref for CommonMarkConverter {
    type Target = MarkdownConverter;

    fn deref(&self) -> &MarkdownConverter {
        &self.0
    }
}

/// `GithubFlavoredMarkdownConverter`: converts GitHub Flavored Markdown to
/// HTML.
#[derive(Debug)]
pub struct GithubFlavoredMarkdownConverter(MarkdownConverter);

impl GithubFlavoredMarkdownConverter {
    /// `new GithubFlavoredMarkdownConverter($config)`: a converter
    /// pre-configured for GFM.
    ///
    /// # Errors
    ///
    /// As [`Environment::new`].
    pub fn new(config: &PhpArray) -> Result<Self> {
        let environment = Environment::new(config)?;
        environment.add_extension(Rc::new(CommonMarkCoreExtension))?;
        environment.add_extension(Rc::new(GithubFlavoredMarkdownExtension))?;

        Ok(Self(MarkdownConverter::new(environment)))
    }

    /// `getEnvironment()`.
    pub const fn get_environment(&self) -> &EnvironmentRef {
        self.0.get_environment()
    }

    /// `convert($input)`.
    ///
    /// # Errors
    ///
    /// As [`MarkdownConverter::convert`].
    pub fn convert(&self, input: impl AsRef<[u8]>) -> Result<RenderedContent> {
        self.0.convert(input)
    }
}

impl Deref for GithubFlavoredMarkdownConverter {
    type Target = MarkdownConverter;

    fn deref(&self) -> &MarkdownConverter {
        &self.0
    }
}
