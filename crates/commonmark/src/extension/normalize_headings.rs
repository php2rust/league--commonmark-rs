//! `NormalizeHeadingsExtension`: heading levels clamped to a range, with
//! skipped levels repaired.
//!
//! Upstream: league/commonmark src/Extension/NormalizeHeadings/NormalizeHeadingsExtension.php src/Extension/NormalizeHeadings/NormalizeHeadingsProcessor.php

#![expect(
    clippy::disallowed_types,
    reason = "the processor is shared like a PHP object by the environment"
)]

use std::cell::RefCell;
use std::rc::Rc;

use php2rs_compatibility_tools::value::{Key, Value, ops};

use crate::config::{Configuration, Expect, ReadOnlyConfiguration};
use crate::environment::{Aware, Environment, ExtensionInterface, WeakEnvironment};
use crate::event::{DOCUMENT_PARSED_EVENT, DocumentParsedEvent};
use crate::exception::{Error, Result};
use crate::extension::common_mark::node::block::Heading;
use crate::node::node_iterator::FLAG_BLOCKS_ONLY;

/// `NormalizeHeadingsExtension`.
#[derive(Debug, Default, Clone, Copy)]
pub struct NormalizeHeadingsExtension;

/// The assertion of the `normalize_headings` structure.
fn min_level_not_above_max_level(config: &Value) -> bool {
    let Value::Array(heading_levels) = config else {
        return false;
    };
    let level = |key: &str| heading_levels.get(&Key::from(key)).map_or(0, ops::to_int);

    level("min_level") <= level("max_level")
}

impl ExtensionInterface for NormalizeHeadingsExtension {
    fn configure_schema(&self, builder: &mut Configuration) {
        builder.add_schema(
            "normalize_headings",
            Expect::structure([
                ("min_level", Expect::int().min(1.0).max(6.0).default(1)),
                ("max_level", Expect::int().min(1.0).max(6.0).default(6)),
                ("rebase_to_min_level", Expect::bool().default(false)),
            ])
            .assert(
                min_level_not_above_max_level,
                Some("\"min_level\" must be less than or equal to \"max_level\""),
            ),
        );
    }

    fn register(&self, environment: &Environment) -> Result<()> {
        let processor = Rc::new(NormalizeHeadingsProcessor::default());
        let listener = Rc::clone(&processor);
        environment.add_event_listener_on(
            DOCUMENT_PARSED_EVENT,
            Rc::new(move |event| {
                event
                    .downcast_mut::<DocumentParsedEvent>()
                    .map_or(Ok(()), |event| listener.invoke(event))
            }),
            processor.as_ref(),
            -99,
        )?;
        Ok(())
    }
}

/// `NormalizeHeadingsProcessor`.
#[derive(Debug, Default)]
pub struct NormalizeHeadingsProcessor {
    environment: RefCell<WeakEnvironment>,
    config: RefCell<Option<ReadOnlyConfiguration>>,
}

impl Aware for NormalizeHeadingsProcessor {
    fn set_environment(&self, environment: &WeakEnvironment) {
        environment.clone_into(&mut self.environment.borrow_mut());
    }

    fn set_configuration(&self, _configuration: &ReadOnlyConfiguration) -> Result<()> {
        let environment = self.environment.borrow().upgrade();
        if let Some(environment) = environment {
            self.set_environment_ref(&environment);
        }
        Ok(())
    }
}

/// A heading the current one is nested within.
#[derive(Debug, Clone, Copy)]
struct Ancestor {
    /// Its original level, which determines the nesting.
    original: i64,
    /// Its new level, which limits how far the current one may descend.
    output: i64,
}

impl NormalizeHeadingsProcessor {
    /// `setEnvironment($environment)`: keeps the configuration of the
    /// environment.
    pub fn set_environment_ref(&self, environment: &Environment) {
        *self.config.borrow_mut() = Some(environment.get_configuration());
    }

    fn config(&self) -> Result<ReadOnlyConfiguration> {
        self.config.borrow().clone().ok_or_else(|| Error::Php {
            class: "Error",
            message: "Typed property League\\CommonMark\\Extension\\NormalizeHeadings\\NormalizeHeadingsProcessor::$config must not be accessed before initialization".to_owned(),
        })
    }

    /// `__invoke($event)`.
    ///
    /// # Errors
    ///
    /// `InvalidConfigurationException` for an invalid option.
    pub fn invoke(&self, event: &DocumentParsedEvent) -> Result<()> {
        let config = self.config()?;
        let min_level = ops::to_int(&config.get("normalize_headings/min_level")?);
        let max_level = ops::to_int(&config.get("normalize_headings/max_level")?);
        let rebase_to_min_level = config
            .get("normalize_headings/rebase_to_min_level")?
            .is_truthy();

        // The headings the current one is nested within
        let mut ancestors: Vec<Ancestor> = Vec::new();

        for node in event.get_document().iterator(FLAG_BLOCKS_ONLY) {
            let Some(mut heading) = node.downcast_mut::<Heading>() else {
                continue;
            };

            let level = heading.level;

            // Pop any headings this one isn't nested within - they're siblings or cousins, not ancestors
            while ancestors
                .last()
                .is_some_and(|parent| level <= parent.original)
            {
                ancestors.pop();
            }

            let new_level = match ancestors.last() {
                None if rebase_to_min_level => min_level,
                None => Self::clamp(level, min_level, max_level),
                // Place this heading exactly one level below its parent, regardless of the level it was
                // written at - unless that would exceed the maximum, in which case it becomes a sibling
                Some(parent) => (parent.output + 1).min(max_level),
            };

            heading.level = new_level;
            ancestors.push(Ancestor {
                original: level,
                output: new_level,
            });
        }
        Ok(())
    }

    fn clamp(level: i64, min_level: i64, max_level: i64) -> i64 {
        min_level.max(level.min(max_level))
    }
}
