//! `Environment`: the configuration, extensions, parsers, renderers and
//! event listeners a converter uses.
//!
//! An environment is shared (an [`EnvironmentRef`]); the components it
//! holds are shared too, and the ones that need the environment or the
//! configuration get them through [`Aware`] when they are added. Getting a
//! parser, a renderer or dispatching an event initializes the extensions
//! first; after that the environment cannot be changed.
//!
//! Upstream: league/commonmark src/Environment/Environment.php src/Environment/EnvironmentAwareInterface.php src/Environment/EnvironmentBuilderInterface.php src/Environment/EnvironmentInterface.php src/Extension/ExtensionInterface.php src/Extension/ConfigurableExtensionInterface.php

#![expect(
    clippy::disallowed_types,
    reason = "the environment and its components are shared like PHP objects by converters, parsers and renderers"
)]

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::fmt;
use std::rc::{Rc, Weak};

use php2rs_compatibility_tools::value::{Object, PhpArray, Value};

use crate::config::{
    Configuration, Expect, ReadOnlyConfiguration, Schema, SharedConfiguration, reader,
};
use crate::delimiter::delimiter_parser::DelimiterParser;
use crate::delimiter::processor::{DelimiterProcessorCollection, SharedDelimiterProcessor};
use crate::event::{
    DOCUMENT_PARSED_EVENT, EventInterface, Listener, ListenerData, SharedEventDispatcher,
};
use crate::exception::{Error, Result};
use crate::extension::common_mark::CommonMarkCoreExtension;
use crate::extension::github_flavored_markdown::GithubFlavoredMarkdownExtension;
use crate::normalizer::{
    self, NormalizerObject, SlugNormalizer, TEXT_NORMALIZER_INTERFACE, UniqueSlugNormalizer,
};
use crate::parser::block::{SharedBlockStartParser, skip_lines_starting_with_letters_parser};
use crate::parser::inline::SharedInlineParser;
use crate::renderer::SharedNodeRenderer;
use crate::util::html_filter;
use crate::util::prioritized_list::PrioritizedList;

/// A shared environment.
pub type EnvironmentRef = Rc<Environment>;
/// The environment as its components hold it.
pub type WeakEnvironment = Weak<Environment>;

/// `EnvironmentAwareInterface` and `ConfigurationAwareInterface`: what a
/// component receives when it is added to an environment. Both default
/// to doing nothing, as for a component that implements neither.
pub trait Aware {
    /// `setEnvironment($environment)`.
    fn set_environment(&self, environment: &WeakEnvironment) {
        let _ = environment;
    }

    /// `setConfiguration($configuration)`.
    ///
    /// # Errors
    ///
    /// When an option the component reads at once is invalid.
    fn set_configuration(&self, configuration: &ReadOnlyConfiguration) -> Result<()> {
        let _ = configuration;
        Ok(())
    }
}

/// An extension as `Any`, for `instanceof`.
pub trait AsAnyExtension {
    /// As `Any`, for downcasting.
    fn as_any(&self) -> &dyn Any;
}

impl<T: Any> AsAnyExtension for T {
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// `ExtensionInterface` (and `ConfigurableExtensionInterface`).
pub trait ExtensionInterface: AsAnyExtension {
    /// `configureSchema($builder)` of a `ConfigurableExtensionInterface`
    /// (nothing for another extension).
    fn configure_schema(&self, builder: &mut Configuration) {
        let _ = builder;
    }

    /// `register($environment)`.
    ///
    /// # Errors
    ///
    /// When a component cannot be added.
    fn register(&self, environment: &Environment) -> Result<()>;
}

/// An extension as the environment keeps it.
pub type SharedExtension = Rc<dyn ExtensionInterface>;

/// `Environment`.
pub struct Environment {
    this: WeakEnvironment,
    extensions: RefCell<Vec<SharedExtension>>,
    uninitialized_extensions: RefCell<Vec<SharedExtension>>,
    extensions_initialized: Cell<bool>,
    block_start_parsers: RefCell<PrioritizedList<SharedBlockStartParser>>,
    inline_parsers: RefCell<PrioritizedList<SharedInlineParser>>,
    delimiter_processors: RefCell<DelimiterProcessorCollection>,
    renderers_by_class: RefCell<HashMap<String, PrioritizedList<SharedNodeRenderer>>>,
    listener_data: RefCell<PrioritizedList<ListenerData>>,
    event_dispatcher: RefCell<Option<SharedEventDispatcher>>,
    config: SharedConfiguration,
    slug_normalizer: RefCell<Option<Object>>,
}

impl fmt::Debug for Environment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Environment")
            .field("extensions_initialized", &self.extensions_initialized.get())
            .finish_non_exhaustive()
    }
}

impl Environment {
    /// `new Environment($config)`.
    ///
    /// # Errors
    ///
    /// Never for the bundled parser added here; the signature follows the
    /// other `add*()` calls.
    pub fn new(config: &PhpArray) -> Result<EnvironmentRef> {
        let mut configuration = Self::create_default_configuration();
        configuration.merge(config);
        let environment = Rc::new_cyclic(|this| Self {
            this: this.clone(),
            extensions: RefCell::new(Vec::new()),
            uninitialized_extensions: RefCell::new(Vec::new()),
            extensions_initialized: Cell::new(false),
            block_start_parsers: RefCell::new(PrioritizedList::default()),
            inline_parsers: RefCell::new(PrioritizedList::default()),
            delimiter_processors: RefCell::new(DelimiterProcessorCollection::new()),
            renderers_by_class: RefCell::new(HashMap::new()),
            listener_data: RefCell::new(PrioritizedList::default()),
            event_dispatcher: RefCell::new(None),
            config: configuration.into_shared(),
            slug_normalizer: RefCell::new(None),
        });

        // Performance optimization: always include a block "parser" that
        // aborts parsing if a line starts with a letter and is therefore
        // unlikely to match any lines as a block start.
        environment.add_block_start_parser(
            Rc::new(skip_lines_starting_with_letters_parser::SkipLinesStartingWithLettersParser),
            249,
        )?;

        Ok(environment)
    }

    /// `getConfiguration()`.
    pub fn get_configuration(&self) -> ReadOnlyConfiguration {
        reader(&self.config)
    }

    /// `mergeConfig($config)` (deprecated upstream since 2.0: the
    /// configuration should be given to [`Environment::new`]).
    ///
    /// # Errors
    ///
    /// `AlreadyInitializedException` once the extensions are initialized.
    pub fn merge_config(&self, config: &PhpArray) -> Result<()> {
        self.assert_uninitialized("Failed to modify configuration.")?;
        self.config.borrow_mut().merge(config);
        Ok(())
    }

    /// `addBlockStartParser($parser, $priority)`.
    ///
    /// # Errors
    ///
    /// `AlreadyInitializedException` once the extensions are initialized.
    pub fn add_block_start_parser(
        &self,
        parser: SharedBlockStartParser,
        priority: i64,
    ) -> Result<&Self> {
        self.assert_uninitialized("Failed to add block start parser.")?;
        self.inject_environment_and_configuration_if_needed(&*parser)?;
        self.block_start_parsers.borrow_mut().add(parser, priority);
        Ok(self)
    }

    /// `addInlineParser($parser, $priority)`.
    ///
    /// # Errors
    ///
    /// `AlreadyInitializedException` once the extensions are initialized.
    pub fn add_inline_parser(&self, parser: SharedInlineParser, priority: i64) -> Result<&Self> {
        self.assert_uninitialized("Failed to add inline parser.")?;
        self.inject_environment_and_configuration_if_needed(&*parser)?;
        self.inline_parsers.borrow_mut().add(parser, priority);
        Ok(self)
    }

    /// `addDelimiterProcessor($processor)`.
    ///
    /// # Errors
    ///
    /// `AlreadyInitializedException` once the extensions are initialized;
    /// `InvalidArgumentException` for a second processor of a character.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "the environment takes the processor, as PHP's addDelimiterProcessor() does"
    )]
    pub fn add_delimiter_processor(&self, processor: SharedDelimiterProcessor) -> Result<&Self> {
        self.assert_uninitialized("Failed to add delimiter processor.")?;
        self.delimiter_processors
            .borrow_mut()
            .add(Rc::clone(&processor))?;
        self.inject_environment_and_configuration_if_needed(&*processor)?;
        Ok(self)
    }

    /// `addRenderer($nodeClass, $renderer, $priority)`.
    ///
    /// # Errors
    ///
    /// `AlreadyInitializedException` once the extensions are initialized.
    pub fn add_renderer(
        &self,
        node_class: &str,
        renderer: SharedNodeRenderer,
        priority: i64,
    ) -> Result<&Self> {
        self.assert_uninitialized("Failed to add renderer.")?;
        self.inject_environment_and_configuration_if_needed(&*renderer)?;
        self.renderers_by_class
            .borrow_mut()
            .entry(node_class.to_owned())
            .or_default()
            .add(renderer, priority);
        Ok(self)
    }

    /// `getBlockStartParsers()`.
    ///
    /// # Errors
    ///
    /// When an extension fails to register.
    pub fn get_block_start_parsers(&self) -> Result<Vec<SharedBlockStartParser>> {
        self.initialize_extensions_if_needed()?;
        Ok(self.block_start_parsers.borrow().iter().cloned().collect())
    }

    /// `getDelimiterProcessors()`.
    ///
    /// # Errors
    ///
    /// When an extension fails to register.
    pub fn get_delimiter_processors(&self) -> Result<DelimiterProcessorCollection> {
        self.initialize_extensions_if_needed()?;
        Ok(self.delimiter_processors.borrow().clone())
    }

    /// `getRenderersForClass($nodeClass)`: the renderers of the class or,
    /// failing that, of its nearest parent class that has some.
    /// `class_chain` is the class and its parents, nearest first.
    ///
    /// # Errors
    ///
    /// When an extension fails to register.
    pub fn get_renderers_for_class(&self, class_chain: &[&str]) -> Result<Vec<SharedNodeRenderer>> {
        self.initialize_extensions_if_needed()?;
        let renderers = self.renderers_by_class.borrow();
        Ok(class_chain
            .iter()
            .find_map(|class| renderers.get(*class))
            .map_or_default(|list| list.iter().cloned().collect()))
    }

    /// `getExtensions()`.
    pub fn get_extensions(&self) -> Vec<SharedExtension> {
        self.extensions.borrow().clone()
    }

    /// `addExtension($extension)`.
    ///
    /// # Errors
    ///
    /// `AlreadyInitializedException` once the extensions are initialized.
    pub fn add_extension(&self, extension: SharedExtension) -> Result<&Self> {
        self.assert_uninitialized("Failed to add extension.")?;
        self.extensions.borrow_mut().push(Rc::clone(&extension));
        extension.configure_schema(&mut self.config.borrow_mut());
        self.uninitialized_extensions.borrow_mut().push(extension);
        Ok(self)
    }

    fn initialize_extensions_if_needed(&self) -> Result<()> {
        if self.extensions_initialized.get() {
            return Ok(());
        }
        self.initialize_extensions()
    }

    fn initialize_extensions(&self) -> Result<()> {
        // Initialize the slug normalizer
        self.get_slug_normalizer()?;

        // Ask all extensions to register their components
        loop {
            let pending = self.uninitialized_extensions.take();
            if pending.is_empty() {
                break;
            }
            for extension in pending {
                extension.register(self)?;
            }
        }

        self.extensions_initialized.set(true);

        // Create the special delimiter parser if any processors were
        // registered
        let processors = self.delimiter_processors.borrow().clone();
        if processors.count() > 0 {
            self.inline_parsers
                .borrow_mut()
                .add(Rc::new(DelimiterParser::new(processors)), i64::MIN);
        }
        Ok(())
    }

    fn inject_environment_and_configuration_if_needed(&self, object: &dyn Aware) -> Result<()> {
        object.set_environment(&self.this);
        object.set_configuration(&self.get_configuration())
    }

    /// `Environment::createCommonMarkEnvironment($config)`.
    ///
    /// # Errors
    ///
    /// As [`Environment::new`].
    pub fn create_common_mark_environment(config: &PhpArray) -> Result<EnvironmentRef> {
        let environment = Self::new(config)?;
        environment.add_extension(Rc::new(CommonMarkCoreExtension))?;
        Ok(environment)
    }

    /// `Environment::createGFMEnvironment($config)`.
    ///
    /// # Errors
    ///
    /// As [`Environment::new`].
    pub fn create_gfm_environment(config: &PhpArray) -> Result<EnvironmentRef> {
        let environment = Self::new(config)?;
        environment.add_extension(Rc::new(CommonMarkCoreExtension))?;
        environment.add_extension(Rc::new(GithubFlavoredMarkdownExtension))?;
        Ok(environment)
    }

    /// `addEventListener($eventClass, $listener, $priority)`.
    ///
    /// # Errors
    ///
    /// `AlreadyInitializedException` once the extensions are initialized.
    pub fn add_event_listener(
        &self,
        event_class: &str,
        listener: Listener,
        priority: i64,
    ) -> Result<&Self> {
        self.assert_uninitialized("Failed to add event listener.")?;
        self.listener_data
            .borrow_mut()
            .add(ListenerData::new(event_class, listener), priority);
        Ok(self)
    }

    /// `addEventListener()` with a callable on an object (`[$object,
    /// 'method']` or an invokable object): the object gets the environment
    /// and the configuration, as PHP gives them to an `*AwareInterface`
    /// callable.
    ///
    /// # Errors
    ///
    /// `AlreadyInitializedException` once the extensions are initialized,
    /// or what the object's `setConfiguration()` returns.
    pub fn add_event_listener_on(
        &self,
        event_class: &str,
        listener: Listener,
        object: &dyn Aware,
        priority: i64,
    ) -> Result<&Self> {
        self.add_event_listener(event_class, listener, priority)?;
        self.inject_environment_and_configuration_if_needed(object)?;
        Ok(self)
    }

    /// `setEventDispatcher($dispatcher)`: events go to it instead of to
    /// the listeners added here.
    pub fn set_event_dispatcher(&self, dispatcher: SharedEventDispatcher) {
        *self.event_dispatcher.borrow_mut() = Some(dispatcher);
    }

    /// `dispatch($event)`.
    ///
    /// # Errors
    ///
    /// When an extension fails to register or a listener fails.
    pub fn dispatch(&self, event: &mut dyn EventInterface) -> Result<()> {
        self.initialize_extensions_if_needed()?;
        let dispatcher = self.event_dispatcher.borrow().clone();
        if let Some(dispatcher) = dispatcher {
            return dispatcher.dispatch(event);
        }
        for listener in self.get_listeners_for_event(event) {
            if event.is_propagation_stopped() {
                return Ok(());
            }
            listener(event)?;
        }
        Ok(())
    }

    /// `getListenersForEvent($event)`.
    pub fn get_listeners_for_event(&self, event: &dyn EventInterface) -> Vec<Listener> {
        self.listener_data
            .borrow()
            .iter()
            .filter(|data| event.is_a(data.get_event()))
            .map(ListenerData::get_listener)
            .collect()
    }

    /// `getInlineParsers()`.
    ///
    /// # Errors
    ///
    /// When an extension fails to register.
    pub fn get_inline_parsers(&self) -> Result<Vec<SharedInlineParser>> {
        self.initialize_extensions_if_needed()?;
        Ok(self.inline_parsers.borrow().iter().cloned().collect())
    }

    /// `getSlugNormalizer()`: a `TextNormalizerInterface` object
    /// (a [`NormalizerObject`]).
    ///
    /// # Errors
    ///
    /// When a `slug_normalizer` option is invalid.
    pub fn get_slug_normalizer(&self) -> Result<Object> {
        if let Some(normalizer) = self.slug_normalizer.borrow().as_ref() {
            return Ok(normalizer.clone());
        }
        let config = self.get_configuration();
        let Value::Object(mut normalizer) = config.get("slug_normalizer/instance")? else {
            return Err(Error::Php {
                class: "AssertionError",
                message: "assert($normalizer instanceof TextNormalizerInterface)".to_owned(),
            });
        };
        if let Some(object) = normalizer.downcast_ref::<NormalizerObject>() {
            object.with(|n| n.set_configuration(&config)).transpose()?;
        }

        let unique = config.get("slug_normalizer/unique")?;
        let is_unique = normalizer.instance_of(normalizer::UNIQUE_SLUG_NORMALIZER_INTERFACE);
        if !matches!(unique, Value::Bool(normalizer::DISABLED)) && !is_unique {
            let reserved: Vec<String> = match config.get("slug_normalizer/reserved")? {
                Value::Array(reserved) => reserved
                    .iter()
                    .filter_map(|(_, v)| v.to_php_string())
                    .map(|s| s.to_string_lossy().into_owned())
                    .collect(),
                _ => Vec::new(),
            };
            let inner = normalizer.clone();
            normalizer = Value::new_object(NormalizerObject::new(UniqueSlugNormalizer::new(
                Box::new(ObjectNormalizer(inner)),
                reserved,
            )))
            .as_object()
            .cloned()
            .unwrap_or(normalizer);
        }

        if normalizer.instance_of(normalizer::UNIQUE_SLUG_NORMALIZER_INTERFACE)
            && matches!(&unique, Value::String(s) if s.as_bytes() == normalizer::PER_DOCUMENT.as_bytes())
        {
            let target = normalizer.clone();
            self.add_event_listener(
                DOCUMENT_PARSED_EVENT,
                Rc::new(move |_event| {
                    if let Some(object) = target.downcast_ref::<NormalizerObject>() {
                        object.with(|n| {
                            if let Some(unique) = n.as_unique_mut() {
                                unique.clear_history();
                            }
                        });
                    }
                    Ok(())
                }),
                -1000,
            )?;
        }

        *self.slug_normalizer.borrow_mut() = Some(normalizer.clone());
        Ok(normalizer)
    }

    fn assert_uninitialized(&self, message: &str) -> Result<()> {
        if self.extensions_initialized.get() {
            return Err(Error::AlreadyInitialized(format!(
                "{message} Extensions have already been initialized."
            )));
        }
        Ok(())
    }

    /// `Environment::createDefaultConfiguration()`.
    pub fn create_default_configuration() -> Configuration {
        let schemas: Vec<(&str, Schema)> = vec![
            (
                "html_input",
                Expect::any_of_values([
                    html_filter::STRIP,
                    html_filter::ALLOW,
                    html_filter::ESCAPE,
                ])
                .default(html_filter::ALLOW),
            ),
            ("allow_unsafe_links", Expect::bool().default(true)),
            ("max_nesting_level", Expect::r#type("int").default(i64::MAX)),
            (
                "max_delimiters_per_line",
                Expect::r#type("int").default(i64::MAX),
            ),
            (
                "renderer",
                Expect::structure([
                    ("block_separator", Expect::string().default("\n")),
                    ("inner_separator", Expect::string().default("\n")),
                    ("soft_break", Expect::string().default("\n")),
                ]),
            ),
            (
                "xml",
                Expect::structure([("max_indentation_level", Expect::int().min(0.0).default(16))]),
            ),
            (
                "slug_normalizer",
                Expect::structure([
                    (
                        "instance",
                        Expect::r#type(TEXT_NORMALIZER_INTERFACE).default(Value::new_object(
                            NormalizerObject::new(SlugNormalizer::default()),
                        )),
                    ),
                    ("max_length", Expect::int().min(0.0).default(255)),
                    (
                        "unique",
                        Expect::any_of_values([
                            Value::Bool(normalizer::DISABLED),
                            Value::from(normalizer::PER_ENVIRONMENT),
                            Value::from(normalizer::PER_DOCUMENT),
                        ])
                        .default(normalizer::PER_DOCUMENT),
                    ),
                    (
                        "reserved",
                        Expect::list_of(Expect::string()).default(PhpArray::new()),
                    ),
                ]),
            ),
        ];
        Configuration::new(schemas)
    }
}

/// A normalizer object used as the inner normalizer of a
/// `UniqueSlugNormalizer` (the same object as the option holds).
#[derive(Debug)]
struct ObjectNormalizer(Object);

impl normalizer::TextNormalizerInterface for ObjectNormalizer {
    fn normalize(&mut self, text: &str, context: &PhpArray) -> String {
        self.0
            .downcast_ref::<NormalizerObject>()
            .and_then(|object| object.with(|n| n.normalize(text, context)))
            .unwrap_or_default()
    }

    fn class(&self) -> &'static str {
        "League\\CommonMark\\Normalizer\\SlugNormalizer"
    }
}
