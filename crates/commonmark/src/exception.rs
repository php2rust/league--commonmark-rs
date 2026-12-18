//! The exceptions this port throws, one variant per upstream exception
//! class; [`Error::class`] names the class.
//!
//! Upstream: league/commonmark src/Exception/AlreadyInitializedException.php src/Exception/CommonMarkException.php src/Exception/IOException.php src/Exception/InvalidArgumentException.php src/Exception/LogicException.php src/Exception/MissingDependencyException.php src/Exception/UnexpectedEncodingException.php src/Parser/ParserLogicException.php src/Renderer/NoMatchingRendererException.php

use std::{error, fmt, result};

/// A thrown exception: its class and its message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// `League\CommonMark\Exception\AlreadyInitializedException`.
    AlreadyInitialized(String),
    /// `League\CommonMark\Exception\InvalidArgumentException`.
    InvalidArgument(String),
    /// `League\CommonMark\Exception\IOException`.
    Io(String),
    /// `League\CommonMark\Exception\LogicException`.
    Logic(String),
    /// `League\CommonMark\Exception\MissingDependencyException`.
    MissingDependency(String),
    /// `League\CommonMark\Exception\UnexpectedEncodingException`.
    UnexpectedEncoding(String),
    /// `League\CommonMark\Parser\ParserLogicException`.
    ParserLogic(String),
    /// `League\CommonMark\Renderer\NoMatchingRendererException`.
    NoMatchingRenderer(String),
    /// `League\CommonMark\Extension\FrontMatter\Exception\InvalidFrontMatterException`:
    /// the message and the exception it wraps.
    InvalidFrontMatter {
        /// The message.
        message: String,
        /// `getPrevious()`.
        previous: Option<Box<Self>>,
    },
    /// `Dflydev\DotAccessData\Exception\DataException`.
    Data(String),
    /// `Dflydev\DotAccessData\Exception\InvalidPathException`.
    InvalidPath(String),
    /// `Dflydev\DotAccessData\Exception\MissingPathException`: the path
    /// and the message.
    MissingPath {
        /// `getPath()`.
        path: String,
        /// The message.
        message: String,
    },
    /// `League\Config\Exception\InvalidConfigurationException`.
    InvalidConfiguration(String),
    /// `League\Config\Exception\InvalidConfigurationException` with the
    /// exception that caused it.
    InvalidConfigurationCausedBy {
        /// The message.
        message: String,
        /// `getPrevious()`.
        previous: Box<Self>,
    },
    /// `League\Config\Exception\UnknownOptionException`: the path and the
    /// message.
    UnknownOption {
        /// `getPath()`.
        path: String,
        /// The message.
        message: String,
    },
    /// `League\Config\Exception\ValidationException`: the first message
    /// and all of them.
    Validation {
        /// The message.
        message: String,
        /// `getMessages()`.
        messages: Vec<String>,
    },
    /// An error PHP itself raises (`\Error`, `\TypeError`, ...): the class
    /// and the message.
    Php {
        /// The class.
        class: &'static str,
        /// The message.
        message: String,
    },
}

impl Error {
    /// The exception's class (`get_class()`).
    pub const fn class(&self) -> &'static str {
        match self {
            Self::AlreadyInitialized(_) => {
                "League\\CommonMark\\Exception\\AlreadyInitializedException"
            }
            Self::InvalidArgument(_) => "League\\CommonMark\\Exception\\InvalidArgumentException",
            Self::Io(_) => "League\\CommonMark\\Exception\\IOException",
            Self::Logic(_) => "League\\CommonMark\\Exception\\LogicException",
            Self::MissingDependency(_) => {
                "League\\CommonMark\\Exception\\MissingDependencyException"
            }
            Self::UnexpectedEncoding(_) => {
                "League\\CommonMark\\Exception\\UnexpectedEncodingException"
            }
            Self::ParserLogic(_) => "League\\CommonMark\\Parser\\ParserLogicException",
            Self::NoMatchingRenderer(_) => {
                "League\\CommonMark\\Renderer\\NoMatchingRendererException"
            }
            Self::InvalidFrontMatter { .. } => {
                "League\\CommonMark\\Extension\\FrontMatter\\Exception\\InvalidFrontMatterException"
            }
            Self::Data(_) => "Dflydev\\DotAccessData\\Exception\\DataException",
            Self::InvalidPath(_) => "Dflydev\\DotAccessData\\Exception\\InvalidPathException",
            Self::MissingPath { .. } => "Dflydev\\DotAccessData\\Exception\\MissingPathException",
            Self::InvalidConfiguration(_) | Self::InvalidConfigurationCausedBy { .. } => {
                "League\\Config\\Exception\\InvalidConfigurationException"
            }
            Self::UnknownOption { .. } => "League\\Config\\Exception\\UnknownOptionException",
            Self::Validation { .. } => "League\\Config\\Exception\\ValidationException",
            Self::Php { class, .. } => class,
        }
    }

    /// `getMessage()`.
    pub fn message(&self) -> &str {
        match self {
            Self::AlreadyInitialized(m)
            | Self::InvalidArgument(m)
            | Self::Io(m)
            | Self::Logic(m)
            | Self::MissingDependency(m)
            | Self::UnexpectedEncoding(m)
            | Self::ParserLogic(m)
            | Self::NoMatchingRenderer(m)
            | Self::Data(m)
            | Self::InvalidPath(m)
            | Self::InvalidConfiguration(m) => m,
            Self::MissingPath { message, .. }
            | Self::InvalidConfigurationCausedBy { message, .. }
            | Self::InvalidFrontMatter { message, .. }
            | Self::Validation { message, .. }
            | Self::UnknownOption { message, .. }
            | Self::Php { message, .. } => message,
        }
    }

    /// `getPrevious()`: the exception that caused this one.
    pub fn get_previous(&self) -> Option<&Self> {
        match self {
            Self::InvalidConfigurationCausedBy { previous, .. } => Some(previous),
            _ => None,
        }
    }

    /// `instanceof $class`, for the classes the upstream hierarchy makes
    /// parents: `CommonMarkException` (every `League\CommonMark`
    /// exception), `DataException` (every dot-access-data exception),
    /// `ConfigurationExceptionInterface`, and the SPL parents.
    pub fn is_instance_of(&self, class: &str) -> bool {
        let own = self.class();
        if own == class {
            return true;
        }
        let in_commonmark = own.starts_with("League\\CommonMark\\");
        match class {
            "League\\CommonMark\\Exception\\CommonMarkException" | "Throwable" => {
                in_commonmark || class == "Throwable"
            }
            "Dflydev\\DotAccessData\\Exception\\DataException" => {
                matches!(self, Self::InvalidPath(_) | Self::MissingPath { .. })
            }
            "League\\Config\\Exception\\ConfigurationExceptionInterface" => matches!(
                self,
                Self::InvalidConfiguration(_)
                    | Self::InvalidConfigurationCausedBy { .. }
                    | Self::UnknownOption { .. }
                    | Self::Validation { .. }
            ),
            "InvalidArgumentException" => {
                matches!(self, Self::InvalidArgument(_) | Self::UnknownOption { .. })
            }
            "League\\Config\\Exception\\InvalidConfigurationException"
            | "UnexpectedValueException" => {
                matches!(
                    self,
                    Self::InvalidConfiguration(_)
                        | Self::InvalidConfigurationCausedBy { .. }
                        | Self::Validation { .. }
                )
            }
            "LogicException" => matches!(self, Self::Logic(_) | Self::AlreadyInitialized(_)),
            "RuntimeException" => matches!(
                self,
                Self::Io(_)
                    | Self::MissingDependency(_)
                    | Self::UnexpectedEncoding(_)
                    | Self::ParserLogic(_)
                    | Self::NoMatchingRenderer(_)
                    | Self::InvalidFrontMatter { .. }
                    | Self::Data(_)
                    | Self::InvalidPath(_)
                    | Self::MissingPath { .. }
                    | Self::InvalidConfiguration(_)
                    | Self::InvalidConfigurationCausedBy { .. }
                    | Self::Validation { .. }
            ),
            _ => false,
        }
    }
}

impl Error {
    /// `getPrevious()`: the exception this one wraps.
    pub fn get_previous(&self) -> Option<&Self> {
        match self {
            Self::InvalidFrontMatter { previous, .. } => previous.as_deref(),
            _ => None,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.class(), self.message())
    }
}

impl error::Error for Error {}

/// The result of a call that can throw.
pub type Result<T> = result::Result<T, Error>;
