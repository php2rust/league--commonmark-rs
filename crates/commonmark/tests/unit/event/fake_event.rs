//! Upstream: league/commonmark tests/unit/Event/FakeEvent.php tests/unit/Event/FakeEventParent.php tests/unit/Event/FakeEventListener.php tests/unit/Event/FakeEventListenerInvokable.php

use std::any::Any;
use std::cell::RefCell;

use php2rs_league_commonmark::config::ReadOnlyConfiguration;
use php2rs_league_commonmark::environment::{Aware, WeakEnvironment};
use php2rs_league_commonmark::event::{ABSTRACT_EVENT, EventInterface, Propagation};
use php2rs_league_commonmark::exception::Result;

/// `League\CommonMark\Tests\Unit\Event\FakeEventParent`.
pub const FAKE_EVENT_PARENT: &str = "League\\CommonMark\\Tests\\Unit\\Event\\FakeEventParent";
/// `League\CommonMark\Tests\Unit\Event\FakeEvent`.
pub const FAKE_EVENT: &str = "League\\CommonMark\\Tests\\Unit\\Event\\FakeEvent";

/// `FakeEvent` (extends `FakeEventParent`, an `AbstractEvent`).
#[derive(Debug, Default)]
pub struct FakeEvent {
    /// `AbstractEvent`'s propagation flag.
    pub propagation: Propagation,
}

impl EventInterface for FakeEvent {
    fn class_chain(&self) -> &'static [&'static str] {
        &[FAKE_EVENT, FAKE_EVENT_PARENT, ABSTRACT_EVENT]
    }

    fn is_propagation_stopped(&self) -> bool {
        self.propagation.is_stopped()
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// `FakeEventListener` (and `FakeEventListenerInvokable`, which only adds
/// `__invoke()`): keeps what the environment injects.
#[derive(Debug, Default)]
pub struct FakeEventListener {
    configuration: RefCell<Option<ReadOnlyConfiguration>>,
    environment: RefCell<Option<WeakEnvironment>>,
}

impl FakeEventListener {
    /// `getConfiguration()`.
    pub fn get_configuration(&self) -> Option<ReadOnlyConfiguration> {
        self.configuration.borrow().clone()
    }

    /// `getEnvironment()`.
    pub fn get_environment(&self) -> Option<WeakEnvironment> {
        self.environment.borrow().clone()
    }
}

impl Aware for FakeEventListener {
    fn set_environment(&self, environment: &WeakEnvironment) {
        *self.environment.borrow_mut() = Some(environment.clone());
    }

    fn set_configuration(&self, configuration: &ReadOnlyConfiguration) -> Result<()> {
        *self.configuration.borrow_mut() = Some(configuration.clone());
        Ok(())
    }
}
