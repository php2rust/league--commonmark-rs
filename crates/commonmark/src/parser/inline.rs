//! Inline parsing: what an inline parser looks for and the interface it
//! implements.
//!
//! Upstream: league/commonmark src/Parser/Inline/InlineParserInterface.php src/Parser/Inline/InlineParserMatch.php

#![expect(
    clippy::disallowed_types,
    reason = "inline parsers are shared like PHP objects by the environment and the engines"
)]

pub mod code_span_scanner;
pub mod newline_parser;

use std::fmt;
use std::rc::Rc;

use php2rs_compatibility_tools::regex::preg_quote;

use super::inline_parser_context::InlineParserContext;
use crate::environment::Aware;
use crate::exception::{Error, Result};

/// `InlineParserInterface`.
pub trait InlineParserInterface: Aware + fmt::Debug {
    /// `getMatchDefinition()`.
    fn get_match_definition(&self) -> InlineParserMatch;

    /// `parse($inlineContext)`: whether the parser handled the text at the
    /// cursor.
    ///
    /// # Errors
    ///
    /// When a pattern cannot be matched or the tree cannot be changed.
    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool>;
}

/// An inline parser as the environment keeps it.
pub type SharedInlineParser = Rc<dyn InlineParserInterface>;

/// `InlineParserMatch`: the pattern an inline parser starts at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlineParserMatch {
    regex: String,
    case_sensitive: bool,
}

fn quote(s: &str) -> String {
    String::from_utf8_lossy(&preg_quote(s.as_bytes(), Some(b'/'))).into_owned()
}

impl InlineParserMatch {
    /// `caseSensitive()`.
    #[must_use]
    pub const fn case_sensitive(mut self) -> Self {
        self.case_sensitive = true;
        self
    }

    /// `getRegex()`: the pattern with its delimiters and flags.
    pub fn get_regex(&self) -> String {
        format!(
            "/{}/{}",
            self.regex,
            if self.case_sensitive { "" } else { "i" }
        )
    }

    /// `InlineParserMatch::string($str)`.
    pub fn string(str: &str) -> Self {
        Self {
            regex: quote(str),
            case_sensitive: false,
        }
    }

    /// `InlineParserMatch::oneOf(...$str)`.
    pub fn one_of(str: &[&str]) -> Self {
        Self {
            regex: str.iter().map(|s| quote(s)).collect::<Vec<_>>().join("|"),
            case_sensitive: false,
        }
    }

    /// `InlineParserMatch::regex($regex)`.
    pub fn regex(regex: &str) -> Self {
        Self {
            regex: regex.to_owned(),
            case_sensitive: false,
        }
    }

    /// `InlineParserMatch::join(...$definitions)`.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` when case-sensitive and
    /// case-insensitive definitions are mixed.
    pub fn join(definitions: &[Self]) -> Result<Self> {
        let mut regex = String::new();
        let mut case_sensitive = None;
        for definition in definitions {
            regex.push('(');
            regex.push_str(&definition.regex);
            regex.push(')');
            match case_sensitive {
                None => case_sensitive = Some(definition.case_sensitive),
                Some(c) if c != definition.case_sensitive => {
                    return Err(Error::InvalidArgument(
                        "Case-sensitive and case-insensitive definitions cannot be combined"
                            .to_owned(),
                    ));
                }
                Some(_) => {}
            }
        }
        Ok(Self {
            regex,
            case_sensitive: case_sensitive.unwrap_or(false),
        })
    }
}
