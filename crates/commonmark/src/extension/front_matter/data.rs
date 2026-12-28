//! The parsers of the front matter's YAML data.
//!
//! Upstream: league/commonmark src/Extension/FrontMatter/Data/FrontMatterDataParserInterface.php src/Extension/FrontMatter/Data/LibYamlFrontMatterParser.php src/Extension/FrontMatter/Data/SymfonyYamlFrontMatterParser.php

use std::fmt;

use php2rs_compatibility_tools::value::Value;

use crate::exception::{Error, Result};

/// `FrontMatterDataParserInterface`.
pub trait FrontMatterDataParserInterface: fmt::Debug {
    /// `parse($frontMatter)`: the parsed data (which may be null, if the
    /// input represents a null value).
    ///
    /// # Errors
    ///
    /// `InvalidFrontMatterException` if parsing fails.
    fn parse(&self, front_matter: &str) -> Result<Value>;
}

/// `LibYamlFrontMatterParser`: the `ext-yaml` extension, which this port
/// has not: it is never capable.
#[derive(Debug, Default, Clone, Copy)]
pub struct LibYamlFrontMatterParser;

impl LibYamlFrontMatterParser {
    /// `LibYamlFrontMatterParser::capable()`: a parser when `ext-yaml` is
    /// loaded (never here).
    pub const fn capable() -> Option<Self> {
        None
    }
}

impl FrontMatterDataParserInterface for LibYamlFrontMatterParser {
    fn parse(&self, _front_matter: &str) -> Result<Value> {
        Err(Error::MissingDependency(
            "Failed to parse yaml: \"ext-yaml\" extension is missing".to_owned(),
        ))
    }
}

/// `SymfonyYamlFrontMatterParser`: symfony/yaml (the `symfony-yaml`
/// feature).
#[derive(Debug, Default, Clone, Copy)]
pub struct SymfonyYamlFrontMatterParser;

impl FrontMatterDataParserInterface for SymfonyYamlFrontMatterParser {
    #[cfg(feature = "symfony-yaml")]
    fn parse(&self, front_matter: &str) -> Result<Value> {
        symfony_yaml::parse(front_matter.as_bytes(), symfony_yaml::Flags::NONE).map_err(|ex| {
            super::exception::wrap(Error::Php {
                class: symfony_yaml::ParseException::CLASS,
                message: ex.get_message().to_string_lossy().into_owned(),
            })
        })
    }

    #[cfg(not(feature = "symfony-yaml"))]
    fn parse(&self, _front_matter: &str) -> Result<Value> {
        Err(Error::MissingDependency(
            "Failed to parse yaml: \"symfony/yaml\" library is missing".to_owned(),
        ))
    }
}
