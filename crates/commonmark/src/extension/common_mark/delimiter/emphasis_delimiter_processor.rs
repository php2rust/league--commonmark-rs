//! `EmphasisDelimiterProcessor`: `*` and `_` runs become emphasis and
//! strong emphasis.
//!
//! Upstream: league/commonmark src/Extension/CommonMark/Delimiter/Processor/EmphasisDelimiterProcessor.php

use std::cell::RefCell;

use crate::config::ReadOnlyConfiguration;
use crate::delimiter::Delimiter;
use crate::delimiter::processor::DelimiterProcessorInterface;
use crate::environment::Aware;
use crate::exception::{Error, Result};
use crate::extension::common_mark::node::inline::{Emphasis, Strong};
use crate::node::Node;

/// `EmphasisDelimiterProcessor`.
#[derive(Debug)]
pub struct EmphasisDelimiterProcessor {
    char: String,
    config: RefCell<Option<ReadOnlyConfiguration>>,
}

impl EmphasisDelimiterProcessor {
    /// `new EmphasisDelimiterProcessor($char)`.
    pub fn new(char: &str) -> Self {
        Self {
            char: char.to_owned(),
            config: RefCell::new(None),
        }
    }

    fn option(&self, key: &str) -> Result<bool> {
        let config = self.config.borrow();
        let config = config.as_ref().ok_or_else(|| Error::Php {
            class: "Error",
            message: "Typed property League\\CommonMark\\Extension\\CommonMark\\Delimiter\\Processor\\EmphasisDelimiterProcessor::$config must not be accessed before initialization".to_owned(),
        })?;
        Ok(config.get(key)?.is_truthy())
    }
}

impl Aware for EmphasisDelimiterProcessor {
    fn set_configuration(&self, configuration: &ReadOnlyConfiguration) -> Result<()> {
        *self.config.borrow_mut() = Some(configuration.clone());
        Ok(())
    }
}

impl DelimiterProcessorInterface for EmphasisDelimiterProcessor {
    fn get_opening_character(&self) -> String {
        self.char.clone()
    }

    fn get_closing_character(&self) -> String {
        self.char.clone()
    }

    fn get_min_length(&self) -> i64 {
        1
    }

    fn get_delimiter_use(&self, opener: &Delimiter, closer: &Delimiter) -> Result<i64> {
        // "Multiple of 3" rule for internal delimiter runs
        if (opener.can_close() || closer.can_open())
            && closer.get_original_length() % 3 != 0
            && (opener.get_original_length() + closer.get_original_length()) % 3 == 0
        {
            return Ok(0);
        }

        // Calculate actual number of delimiters used from this closer
        if opener.get_length() >= 2 && closer.get_length() >= 2 {
            if self.option("commonmark/enable_strong")? {
                return Ok(2);
            }

            return Ok(0);
        }

        if self.option("commonmark/enable_em")? {
            return Ok(1);
        }

        Ok(0)
    }

    fn process(&self, opener: &Node, closer: &Node, delimiter_use: i64) -> Result<()> {
        let emphasis = match delimiter_use {
            1 => Emphasis::node(Some(&self.char)),
            2 => Strong::node(Some(&format!("{0}{0}", self.char))),
            _ => return Ok(()),
        };

        let mut next = opener.next();
        while let Some(current) = next.filter(|n| !n.ptr_eq(closer)) {
            let tmp = current.next();
            emphasis.append_child(&current)?;
            next = tmp;
        }

        opener.insert_after(&emphasis)
    }

    fn get_cache_key(&self, closer: &Delimiter) -> Option<String> {
        Some(format!(
            "{}-{}-{}-{}",
            self.char,
            if closer.can_open() {
                "canOpen"
            } else {
                "cannotOpen"
            },
            closer.get_original_length() % 3,
            // getDelimiterUse() only ever asks whether the closer's length is
            // >= 2, so lengths beyond that are interchangeable. Clamping keeps
            // the key space bounded, which is what makes the delimiter
            // stack's lower-bound cache amortize.
            closer.get_length().min(2),
        ))
    }
}
