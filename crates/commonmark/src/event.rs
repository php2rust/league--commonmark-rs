//! The events the parser and renderers dispatch through the environment.
//!
//! An event is a [`EventInterface`] object; a listener receives it as
//! `&mut dyn EventInterface` and downcasts it to the class it listens
//! for.
//!
//! Upstream: league/commonmark src/Event/AbstractEvent.php src/Event/DocumentParsedEvent.php src/Event/DocumentPreParsedEvent.php src/Event/DocumentPreRenderEvent.php src/Event/DocumentRenderedEvent.php src/Event/ListenerData.php

#![expect(
    clippy::disallowed_types,
    reason = "a listener is a PHP callable the environment keeps and calls for each event"
)]

use std::any::Any;
use std::fmt;
use std::rc::Rc;

use crate::exception::Result;
use crate::input::MarkdownInput;
use crate::node::Node;
use crate::output::RenderedContent;

/// `League\CommonMark\Event\AbstractEvent`.
pub const ABSTRACT_EVENT: &str = "League\\CommonMark\\Event\\AbstractEvent";
/// `League\CommonMark\Event\DocumentParsedEvent`.
pub const DOCUMENT_PARSED_EVENT: &str = "League\\CommonMark\\Event\\DocumentParsedEvent";
/// `League\CommonMark\Event\DocumentPreParsedEvent`.
pub const DOCUMENT_PRE_PARSED_EVENT: &str = "League\\CommonMark\\Event\\DocumentPreParsedEvent";
/// `League\CommonMark\Event\DocumentPreRenderEvent`.
pub const DOCUMENT_PRE_RENDER_EVENT: &str = "League\\CommonMark\\Event\\DocumentPreRenderEvent";
/// `League\CommonMark\Event\DocumentRenderedEvent`.
pub const DOCUMENT_RENDERED_EVENT: &str = "League\\CommonMark\\Event\\DocumentRenderedEvent";

/// `Psr\EventDispatcher\EventDispatcherInterface`: the one method the
/// environment calls (psr/event-dispatcher has no port of its own).
pub trait EventDispatcherInterface {
    /// `dispatch($event)`.
    ///
    /// # Errors
    ///
    /// When a listener fails.
    fn dispatch(&self, event: &mut dyn EventInterface) -> Result<()>;
}

/// An event dispatcher as the environment keeps it.
pub type SharedEventDispatcher = Rc<dyn EventDispatcherInterface>;

/// An event object.
pub trait EventInterface: Any {
    /// The class and its parents, nearest first (for `is_a()`).
    fn class_chain(&self) -> &'static [&'static str];

    /// `isPropagationStopped()` (`false` for an event that is not
    /// stoppable).
    fn is_propagation_stopped(&self) -> bool {
        false
    }

    /// The `Any` view, to downcast.
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

impl dyn EventInterface {
    /// `is_a($event, $class)`.
    pub fn is_a(&self, class: &str) -> bool {
        self.class_chain().contains(&class)
    }

    /// The event as `T`, if it is one.
    pub fn downcast_mut<T: EventInterface>(&mut self) -> Option<&mut T> {
        self.as_any_mut().downcast_mut()
    }
}

/// A listener: a callable that receives the event.
pub type Listener = Rc<dyn Fn(&mut dyn EventInterface) -> Result<()>>;

/// `ListenerData`: the event class a listener listens for.
#[derive(Clone)]
pub struct ListenerData {
    event: String,
    listener: Listener,
}

impl fmt::Debug for ListenerData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ListenerData")
            .field("event", &self.event)
            .finish_non_exhaustive()
    }
}

impl ListenerData {
    /// `new ListenerData($event, $listener)`.
    pub fn new(event: impl Into<String>, listener: Listener) -> Self {
        Self {
            event: event.into(),
            listener,
        }
    }

    /// `getEvent()`.
    pub fn get_event(&self) -> &str {
        &self.event
    }

    /// `getListener()`.
    pub fn get_listener(&self) -> Listener {
        Rc::clone(&self.listener)
    }
}

/// `AbstractEvent`'s propagation flag.
#[derive(Debug, Clone, Copy, Default)]
pub struct Propagation {
    stopped: bool,
}

impl Propagation {
    /// `stopPropagation()`.
    pub const fn stop(&mut self) {
        self.stopped = true;
    }

    /// `isPropagationStopped()`.
    pub const fn is_stopped(self) -> bool {
        self.stopped
    }
}

macro_rules! event_class {
    ($type:ty, $class:expr) => {
        impl EventInterface for $type {
            fn class_chain(&self) -> &'static [&'static str] {
                &[$class, ABSTRACT_EVENT]
            }

            fn is_propagation_stopped(&self) -> bool {
                self.propagation.is_stopped()
            }

            fn as_any_mut(&mut self) -> &mut dyn Any {
                self
            }
        }

        impl $type {
            /// `stopPropagation()`.
            pub const fn stop_propagation(&mut self) {
                self.propagation.stop();
            }
        }
    };
}

/// `DocumentParsedEvent`.
#[derive(Debug)]
pub struct DocumentParsedEvent {
    document: Node,
    propagation: Propagation,
}

impl DocumentParsedEvent {
    /// `new DocumentParsedEvent($document)`.
    pub fn new(document: Node) -> Self {
        Self {
            document,
            propagation: Propagation::default(),
        }
    }

    /// `getDocument()`.
    pub const fn get_document(&self) -> &Node {
        &self.document
    }
}

event_class!(DocumentParsedEvent, DOCUMENT_PARSED_EVENT);

/// `DocumentPreParsedEvent`.
#[derive(Debug)]
pub struct DocumentPreParsedEvent {
    document: Node,
    markdown: MarkdownInput,
    propagation: Propagation,
}

impl DocumentPreParsedEvent {
    /// `new DocumentPreParsedEvent($document, $markdown)`.
    pub fn new(document: Node, markdown: MarkdownInput) -> Self {
        Self {
            document,
            markdown,
            propagation: Propagation::default(),
        }
    }

    /// `getDocument()`.
    pub const fn get_document(&self) -> &Node {
        &self.document
    }

    /// `getMarkdown()`.
    pub const fn get_markdown(&self) -> &MarkdownInput {
        &self.markdown
    }

    /// `replaceMarkdown($markdownInput)`.
    pub fn replace_markdown(&mut self, markdown: MarkdownInput) {
        self.markdown = markdown;
    }

    /// The markdown, taken out of the event.
    pub fn into_markdown(self) -> MarkdownInput {
        self.markdown
    }
}

event_class!(DocumentPreParsedEvent, DOCUMENT_PRE_PARSED_EVENT);

/// `DocumentPreRenderEvent`.
#[derive(Debug)]
pub struct DocumentPreRenderEvent {
    document: Node,
    format: String,
    propagation: Propagation,
}

impl DocumentPreRenderEvent {
    /// `new DocumentPreRenderEvent($document, $format)`.
    pub fn new(document: Node, format: impl Into<String>) -> Self {
        Self {
            document,
            format: format.into(),
            propagation: Propagation::default(),
        }
    }

    /// `getDocument()`.
    pub const fn get_document(&self) -> &Node {
        &self.document
    }

    /// `getFormat()`.
    pub fn get_format(&self) -> &str {
        &self.format
    }
}

event_class!(DocumentPreRenderEvent, DOCUMENT_PRE_RENDER_EVENT);

/// `DocumentRenderedEvent`.
#[derive(Debug)]
pub struct DocumentRenderedEvent {
    output: RenderedContent,
    propagation: Propagation,
}

impl DocumentRenderedEvent {
    /// `new DocumentRenderedEvent($output)`.
    pub fn new(output: RenderedContent) -> Self {
        Self {
            output,
            propagation: Propagation::default(),
        }
    }

    /// `getOutput()`.
    pub const fn get_output(&self) -> &RenderedContent {
        &self.output
    }

    /// `replaceOutput($output)`.
    pub fn replace_output(&mut self, output: RenderedContent) {
        self.output = output;
    }

    /// The output, taken out of the event.
    pub fn into_output(self) -> RenderedContent {
        self.output
    }
}

event_class!(DocumentRenderedEvent, DOCUMENT_RENDERED_EVENT);
