//! Delimiter processors: what a pair of delimiter runs becomes.
//!
//! Upstream: league/commonmark src/Delimiter/Processor/DelimiterProcessorInterface.php src/Delimiter/Processor/CacheableDelimiterProcessorInterface.php src/Delimiter/Processor/NonWrappingDelimiterProcessorInterface.php src/Delimiter/Processor/DelimiterProcessorCollection.php src/Delimiter/Processor/DelimiterProcessorCollectionInterface.php src/Delimiter/Processor/StaggeredDelimiterProcessor.php src/Delimiter/Processor/TransparentDelimiterProcessorInterface.php

#![expect(
    clippy::disallowed_types,
    reason = "processors are shared like PHP objects by the environment, the collection and staggered processors"
)]

use std::cell::RefCell;
use std::cmp::Reverse;
use std::fmt;
use std::rc::Rc;

use super::Delimiter;
use crate::environment::Aware;
use crate::exception::{Error, Result};
use crate::node::Node;

/// `DelimiterProcessorInterface` (with the optional
/// `CacheableDelimiterProcessorInterface` and
/// `NonWrappingDelimiterProcessorInterface`).
pub trait DelimiterProcessorInterface: Aware + fmt::Debug {
    /// `getOpeningCharacter()`.
    fn get_opening_character(&self) -> String;

    /// `getClosingCharacter()`.
    fn get_closing_character(&self) -> String;

    /// `getMinLength()`.
    fn get_min_length(&self) -> i64;

    /// `getDelimiterUse($opener, $closer)`.
    ///
    /// # Errors
    ///
    /// When a configuration option cannot be read.
    fn get_delimiter_use(&self, opener: &Delimiter, closer: &Delimiter) -> Result<i64>;

    /// `process($opener, $closer, $delimiterUse)`.
    ///
    /// # Errors
    ///
    /// When the tree cannot be changed.
    fn process(&self, opener: &Node, closer: &Node, delimiter_use: i64) -> Result<()>;

    /// `getCacheKey($closer)` of a `CacheableDelimiterProcessorInterface`
    /// (`None` for another processor).
    fn get_cache_key(&self, closer: &Delimiter) -> Option<String> {
        let _ = closer;
        None
    }

    /// Whether it is a `NonWrappingDelimiterProcessorInterface`.
    fn is_non_wrapping(&self) -> bool {
        false
    }

    /// Whether it is a `TransparentDelimiterProcessorInterface`: its
    /// delimiters should not stop the ones next to them from opening or
    /// closing.
    ///
    /// Delimiters are usually punctuation, so in `a**~~b~~**c` the tildes
    /// would keep the asterisks from being emphasis, even though `a**b**c`
    /// is. If the processor for the tildes is transparent, the asterisks can
    /// also open or close as if the tildes were not there.
    ///
    /// This applies to other delimiters handled by delimiter processors, but
    /// not to ones added by custom inline parsers. The run must be long
    /// enough for its processor, but does not have to be paired. This only
    /// adds ways to open or close, but some input can still lose formatting,
    /// since its delimiters may be paired differently.
    fn is_transparent(&self) -> bool {
        false
    }

    /// The processor as a [`StaggeredDelimiterProcessor`], if it is one.
    fn as_staggered(&self) -> Option<&StaggeredDelimiterProcessor> {
        None
    }
}

/// A processor shared by the environment and its collection.
pub type SharedDelimiterProcessor = Rc<dyn DelimiterProcessorInterface>;

/// `DelimiterProcessorCollection`.
#[derive(Debug, Clone, Default)]
pub struct DelimiterProcessorCollection {
    processors_by_char: Vec<(String, SharedDelimiterProcessor)>,
}

impl DelimiterProcessorCollection {
    /// `new DelimiterProcessorCollection()`.
    pub fn new() -> Self {
        Self::default()
    }

    /// `add($processor)`.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` when a processor for the character
    /// already exists.
    pub fn add(&mut self, processor: SharedDelimiterProcessor) -> Result<()> {
        let opening = processor.get_opening_character();
        let closing = processor.get_closing_character();

        if opening == closing {
            let old = self.get_delimiter_processor(&opening);
            match old {
                Some(old) if old.get_opening_character() == old.get_closing_character() => {
                    self.add_staggered_delimiter_processor_for_char(&opening, old, processor)
                }
                _ => self.add_delimiter_processor_for_char(&opening, processor),
            }
        } else {
            self.add_delimiter_processor_for_char(&opening, Rc::clone(&processor))?;
            self.add_delimiter_processor_for_char(&closing, processor)
        }
    }

    /// `getDelimiterProcessor($char)`.
    pub fn get_delimiter_processor(&self, char: &str) -> Option<SharedDelimiterProcessor> {
        self.processors_by_char
            .iter()
            .find(|(c, _)| c == char)
            .map(|(_, p)| Rc::clone(p))
    }

    /// `getDelimiterCharacters()`.
    pub fn get_delimiter_characters(&self) -> Vec<String> {
        self.processors_by_char
            .iter()
            .map(|(c, _)| c.clone())
            .collect()
    }

    fn add_delimiter_processor_for_char(
        &mut self,
        delimiter_char: &str,
        processor: SharedDelimiterProcessor,
    ) -> Result<()> {
        if self.get_delimiter_processor(delimiter_char).is_some() {
            return Err(Error::InvalidArgument(format!(
                "Delim processor for character \"{}\" already exists",
                processor.get_opening_character()
            )));
        }
        self.processors_by_char
            .push((delimiter_char.to_owned(), processor));
        Ok(())
    }

    fn add_staggered_delimiter_processor_for_char(
        &mut self,
        opening: &str,
        old: SharedDelimiterProcessor,
        new: SharedDelimiterProcessor,
    ) -> Result<()> {
        let staggered: SharedDelimiterProcessor = if old.as_staggered().is_some() {
            old
        } else {
            Rc::new(StaggeredDelimiterProcessor::new(opening, old)?)
        };
        if let Some(s) = staggered.as_staggered() {
            s.add(new)?;
        }
        if let Some(entry) = self
            .processors_by_char
            .iter_mut()
            .find(|(c, _)| c == opening)
        {
            entry.1 = staggered;
        }
        Ok(())
    }

    /// `count()`.
    pub const fn count(&self) -> usize {
        self.processors_by_char.len()
    }
}

/// `StaggeredDelimiterProcessor`: several processors for one character,
/// chosen by the run's length.
#[derive(Debug)]
pub struct StaggeredDelimiterProcessor {
    delimiter_char: String,
    min_length: RefCell<i64>,
    /// Keyed by minimum length, longest first.
    processors: RefCell<Vec<(i64, SharedDelimiterProcessor)>>,
}

impl StaggeredDelimiterProcessor {
    /// `new StaggeredDelimiterProcessor($char, $processor)`.
    ///
    /// # Errors
    ///
    /// As [`StaggeredDelimiterProcessor::add`].
    pub fn new(char: &str, processor: SharedDelimiterProcessor) -> Result<Self> {
        let this = Self {
            delimiter_char: char.to_owned(),
            min_length: RefCell::new(0),
            processors: RefCell::new(Vec::new()),
        };
        this.add(processor)?;
        Ok(this)
    }

    /// `add($processor)`.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` when a processor for the same minimum
    /// length exists.
    pub fn add(&self, processor: SharedDelimiterProcessor) -> Result<()> {
        let len = processor.get_min_length();
        let mut processors = self.processors.borrow_mut();
        if processors.iter().any(|(l, _)| *l == len) {
            return Err(Error::InvalidArgument(format!(
                "Cannot add two delimiter processors for char \"{}\" and minimum length {len}",
                self.delimiter_char
            )));
        }
        processors.push((len, processor));
        processors.sort_by_key(|a| Reverse(a.0));
        let mut min_length = self.min_length.borrow_mut();
        *min_length = (*min_length).min(len);
        Ok(())
    }

    /// `getProcessorForLength($len)`.
    pub fn get_processor_for_length(&self, len: i64) -> Option<SharedDelimiterProcessor> {
        let processors = self.processors.borrow();
        // Find the "longest" processor which can handle this length
        processors
            .iter()
            .find(|(_, p)| p.get_min_length() <= len)
            .or_else(|| processors.first())
            .map(|(_, p)| Rc::clone(p))
    }
}

impl Aware for StaggeredDelimiterProcessor {}

impl DelimiterProcessorInterface for StaggeredDelimiterProcessor {
    fn get_opening_character(&self) -> String {
        self.delimiter_char.clone()
    }

    fn get_closing_character(&self) -> String {
        self.delimiter_char.clone()
    }

    fn get_min_length(&self) -> i64 {
        *self.min_length.borrow()
    }

    fn get_delimiter_use(&self, opener: &Delimiter, closer: &Delimiter) -> Result<i64> {
        self.get_processor_for_length(opener.get_length())
            .map_or(Ok(0), |p| p.get_delimiter_use(opener, closer))
    }

    fn process(&self, opener: &Node, closer: &Node, delimiter_use: i64) -> Result<()> {
        self.get_processor_for_length(delimiter_use)
            .map_or(Ok(()), |p| p.process(opener, closer, delimiter_use))
    }

    fn as_staggered(&self) -> Option<&StaggeredDelimiterProcessor> {
        Some(self)
    }
}
