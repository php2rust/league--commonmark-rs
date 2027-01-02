//! Upstream: league/commonmark tests/unit/Environment/EnvironmentTest.php

use std::cell::{Cell, RefCell};
use std::ops::Deref;
use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};

use php2rs_compatibility_tools::value::value::same_object;
use php2rs_compatibility_tools::value::{Object, PhpArray, Value};
use php2rs_league_commonmark::config::{Configuration, Expect, Schema};
use php2rs_league_commonmark::delimiter::{Delimiter, DelimiterProcessorInterface};
use php2rs_league_commonmark::environment::{
    Aware, Environment, EnvironmentRef, ExtensionInterface,
};
use php2rs_league_commonmark::event::{
    ABSTRACT_EVENT, DocumentParsedEvent, EventDispatcherInterface, EventInterface,
};
use php2rs_league_commonmark::exception::Result;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::github_flavored_markdown::GithubFlavoredMarkdownExtension;
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::node::block::Document;
use php2rs_league_commonmark::normalizer::{
    NormalizerObject, SlugNormalizer, TextNormalizerInterface, UniqueSlugNormalizer,
    UniqueSlugNormalizerInterface,
};
use php2rs_league_commonmark::parser::Cursor;
use php2rs_league_commonmark::parser::block::skip_lines_starting_with_letters_parser::SkipLinesStartingWithLettersParser;
use php2rs_league_commonmark::parser::block::{
    BlockStart, BlockStartParserInterface, SharedBlockStartParser,
};
use php2rs_league_commonmark::parser::inline::{
    InlineParserInterface, InlineParserMatch, SharedInlineParser,
};
use php2rs_league_commonmark::parser::inline_parser_context::InlineParserContext;
use php2rs_league_commonmark::parser::markdown_parser::MarkdownParserState;
use php2rs_league_commonmark::renderer::{
    ChildNodeRendererInterface, NodeRendererInterface, SharedNodeRenderer,
};
use php2rs_league_commonmark::share;
use php2rs_league_commonmark::util::html_element::Html;
use php2rs_league_commonmark::util::html_filter;

use super::fakes::{
    FAKE_BLOCK1, FAKE_BLOCK1_CHAIN, FAKE_BLOCK3, FAKE_BLOCK3_CHAIN, FakeInjectableBlockStartParser,
    FakeInjectableDelimiterProcessor, FakeInjectableInlineParser, FakeInjectableRenderer,
};
use crate::support::{assert_error, json_array};
use crate::unit::event::fake_event::{FAKE_EVENT, FAKE_EVENT_PARENT, FakeEvent, FakeEventListener};

const ALREADY_INITIALIZED: &str = "League\\CommonMark\\Exception\\AlreadyInitializedException";

fn environment() -> EnvironmentRef {
    Environment::new(&PhpArray::new()).unwrap()
}

/// `createMock(ExtensionInterface::class)` expecting `register()` once with
/// the environment.
#[derive(Debug, Default)]
struct MockExtension {
    registered_with: RefCell<Vec<usize>>,
}

impl ExtensionInterface for MockExtension {
    fn register(&self, environment: &Environment) -> Result<()> {
        self.registered_with
            .borrow_mut()
            .push(ptr::from_ref(environment).addr());
        Ok(())
    }
}

/// `createMock(BlockStartParserInterface::class)`.
#[derive(Debug, Default)]
struct MockBlockStartParser;

impl Aware for MockBlockStartParser {}

impl BlockStartParserInterface for MockBlockStartParser {
    fn try_start(
        &self,
        _cursor: &mut Cursor,
        _parser_state: &MarkdownParserState,
    ) -> Result<Option<BlockStart>> {
        Ok(BlockStart::none())
    }
}

/// `createMock(InlineParserInterface::class)`.
#[derive(Debug, Default)]
struct MockInlineParser;

impl Aware for MockInlineParser {}

impl InlineParserInterface for MockInlineParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        InlineParserMatch::string("")
    }

    fn parse(&self, _inline_context: &mut InlineParserContext) -> Result<bool> {
        Ok(false)
    }
}

/// `createMock(NodeRendererInterface::class)`.
#[derive(Debug, Default)]
struct MockRenderer;

impl Aware for MockRenderer {}

impl NodeRendererInterface for MockRenderer {
    fn render(
        &self,
        _node: &Node,
        _child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Ok(None)
    }
}

/// `createMock(DelimiterProcessorInterface::class)` whose
/// `getOpeningCharacter()` returns `*`.
#[derive(Debug, Default)]
struct MockDelimiterProcessor;

impl Aware for MockDelimiterProcessor {}

impl DelimiterProcessorInterface for MockDelimiterProcessor {
    fn get_opening_character(&self) -> String {
        "*".to_owned()
    }

    fn get_closing_character(&self) -> String {
        String::new()
    }

    fn get_min_length(&self) -> i64 {
        0
    }

    fn get_delimiter_use(&self, _opener: &Delimiter, _closer: &Delimiter) -> Result<i64> {
        Ok(0)
    }

    fn process(&self, _opener: &Node, _closer: &Node, _delimiter_use: i64) -> Result<()> {
        Ok(())
    }
}

fn contains_parser(parsers: &[SharedBlockStartParser], parser: &SharedBlockStartParser) -> bool {
    parsers
        .iter()
        .any(|p| SharedBlockStartParser::ptr_eq(p, parser))
}

#[test]
fn testAddGetExtensions() {
    let environment = environment();
    assert_eq!(environment.get_extensions().len(), 0);

    let first_extension = share(MockExtension::default());
    environment.add_extension(first_extension.clone()).unwrap();

    let extensions = environment.get_extensions();
    assert_eq!(extensions.len(), 1);
    assert!(extensions[0].as_any().is::<MockExtension>());

    let second_extension = share(MockExtension::default());
    environment.add_extension(second_extension.clone()).unwrap();

    let extensions = environment.get_extensions();

    assert_eq!(extensions.len(), 2);
    assert!(ptr::addr_eq(
        extensions[0].as_any(),
        ptr::from_ref(&*first_extension)
    ));
    assert!(ptr::addr_eq(
        extensions[1].as_any(),
        ptr::from_ref(&*second_extension)
    ));

    // Trigger initialization
    environment.get_block_start_parsers().unwrap();

    let address = ptr::from_ref(&*environment).addr();
    assert_eq!(*first_extension.registered_with.borrow(), [address]);
    assert_eq!(*second_extension.registered_with.borrow(), [address]);
}

#[test]
fn testConstructor() {
    let config = json_array(r#"{"max_nesting_level": 42}"#);
    let environment = Environment::new(&config).unwrap();
    assert_eq!(
        environment
            .get_configuration()
            .get("max_nesting_level")
            .unwrap(),
        Value::from(42)
    );
}

/// `getConfiguration()` returns a `ReadOnlyConfiguration`, which by its
/// type is not a `MutableConfigurationInterface`.
#[test]
fn testGetConfiguration() {
    let config = json_array(r#"{"max_nesting_level": 3}"#);
    let environment = Environment::new(&config).unwrap();

    let configuration = environment.get_configuration();
    assert_eq!(
        configuration.get("max_nesting_level").unwrap(),
        Value::from(3)
    );
}

/// The anonymous `ConfigurableExtensionInterface` of
/// `createEnvironmentWithSchema()`.
struct SchemaExtension {
    schemas: Vec<(&'static str, Schema)>,
}

impl ExtensionInterface for SchemaExtension {
    fn configure_schema(&self, builder: &mut Configuration) {
        for (key, schema) in &self.schemas {
            builder.add_schema(key, schema.clone());
        }
    }

    fn register(&self, _environment: &Environment) -> Result<()> {
        Ok(())
    }
}

fn create_environment_with_schema(schemas: Vec<(&'static str, Schema)>) -> EnvironmentRef {
    let environment = environment();
    environment
        .add_extension(share(SchemaExtension { schemas }))
        .unwrap();
    environment
}

#[test]
fn testMergeConfig() {
    let environment =
        create_environment_with_schema(vec![("foo", Expect::string()), ("test", Expect::string())]);
    let get = |key: &str| environment.get_configuration().get(key).unwrap();

    environment
        .merge_config(&json_array(r#"{"foo": "foo"}"#))
        .unwrap();

    assert_eq!(get("foo"), Value::from("foo"));
    assert_eq!(get("test"), Value::Null);

    environment
        .merge_config(&json_array(r#"{"test": "123", "foo": "bar"}"#))
        .unwrap();

    assert_eq!(get("foo"), Value::from("bar"));
    assert_eq!(get("test"), Value::from("123"));

    environment
        .merge_config(&json_array(r#"{"test": "456"}"#))
        .unwrap();

    assert_eq!(get("foo"), Value::from("bar"));
    assert_eq!(get("test"), Value::from("456"));
}

#[test]
fn testMergeConfigAfterInit() {
    let environment = environment();
    // This triggers the initialization
    environment.get_block_start_parsers().unwrap();
    assert_error(
        environment.merge_config(&json_array(r#"{"foo": "bar"}"#)),
        ALREADY_INITIALIZED,
        "",
    );
}

#[test]
fn testAddBlockStartParserAndGetter() {
    let environment = environment();

    let parser: SharedBlockStartParser = share(MockBlockStartParser);
    environment
        .add_block_start_parser(parser.clone(), 0)
        .unwrap();

    assert!(contains_parser(
        &environment.get_block_start_parsers().unwrap(),
        &parser
    ));
}

#[test]
fn testAddBlockStartParserFailsAfterInitialization() {
    let environment = environment();

    // This triggers the initialization
    environment.get_block_start_parsers().unwrap();

    assert_error(
        environment.add_block_start_parser(share(MockBlockStartParser), 0),
        ALREADY_INITIALIZED,
        "",
    );
}

#[test]
fn testAddRenderer() {
    let environment = environment();

    let renderer: SharedNodeRenderer = share(MockRenderer);
    environment
        .add_renderer("MyClass", renderer.clone(), 0)
        .unwrap();

    assert!(
        environment
            .get_renderers_for_class(&["MyClass"])
            .unwrap()
            .iter()
            .any(|r| SharedNodeRenderer::ptr_eq(r, &renderer))
    );
}

#[test]
fn testAddRendererFailsAfterInitialization() {
    let environment = environment();

    // This triggers the initialization
    environment.get_renderers_for_class(&["MyClass"]).unwrap();

    assert_error(
        environment.add_renderer("MyClass", share(MockRenderer), 0),
        ALREADY_INITIALIZED,
        "",
    );
}

#[test]
fn testAddInlineParserFailsAfterInitialization() {
    let environment = environment();

    // This triggers the initialization
    environment.get_inline_parsers().unwrap();

    assert_error(
        environment.add_inline_parser(share(MockInlineParser), 0),
        ALREADY_INITIALIZED,
        "",
    );
}

#[test]
fn testAddDelimiterProcessor() {
    let environment = environment();

    let processor = share(MockDelimiterProcessor);
    environment
        .add_delimiter_processor(processor.clone())
        .unwrap();

    let found = environment
        .get_delimiter_processors()
        .unwrap()
        .get_delimiter_processor("*")
        .unwrap();
    assert!(ptr::addr_eq(
        ptr::from_ref(&*found),
        ptr::from_ref(&*processor)
    ));
}

#[test]
fn testAddDelimiterProcessorFailsAfterInitialization() {
    let environment = environment();

    // This triggers the initialization
    environment.get_delimiter_processors().unwrap();

    assert_error(
        environment.add_delimiter_processor(share(MockDelimiterProcessor)),
        ALREADY_INITIALIZED,
        "",
    );
}

#[test]
fn testGetRendererForUnknownClass() {
    let environment = environment();
    environment
        .add_renderer(FAKE_BLOCK3, share(MockRenderer), 0)
        .unwrap();

    assert!(
        environment
            .get_renderers_for_class(FAKE_BLOCK1_CHAIN)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn testGetRendererForSubClass() {
    let environment = environment();
    let mock_renderer: SharedNodeRenderer = share(MockRenderer);
    environment
        .add_renderer(FAKE_BLOCK1, mock_renderer.clone(), 0)
        .unwrap();

    // Ensure the parent renderer is returned
    let first = environment
        .get_renderers_for_class(FAKE_BLOCK3_CHAIN)
        .unwrap();
    assert!(SharedNodeRenderer::ptr_eq(&first[0], &mock_renderer));
    // Check again to ensure any cached result is also the same
    let first = environment
        .get_renderers_for_class(FAKE_BLOCK3_CHAIN)
        .unwrap();
    assert!(SharedNodeRenderer::ptr_eq(&first[0], &mock_renderer));
}

#[test]
fn testAddExtensionAndGetter() {
    let environment = environment();

    let extension = share(MockExtension::default());
    environment.add_extension(extension.clone()).unwrap();

    assert!(
        environment
            .get_extensions()
            .iter()
            .any(|e| ptr::addr_eq(e.as_any(), ptr::from_ref(&*extension)))
    );
}

#[test]
fn testAddExtensionFailsAfterInitialization() {
    let environment = environment();

    // This triggers the initialization
    environment.get_renderers_for_class(&["MyClass"]).unwrap();

    assert_error(
        environment.add_extension(share(MockExtension::default())),
        ALREADY_INITIALIZED,
        "",
    );
}

#[test]
fn testInjectableBlockStartParsersGetInjected() {
    let environment = environment();

    let parser = share(FakeInjectableBlockStartParser::default());
    environment
        .add_block_start_parser(parser.clone(), 0)
        .unwrap();

    // Trigger initialization
    environment.get_block_start_parsers().unwrap();

    assert!(parser.both_were_injected());
}

#[test]
fn testInjectableRenderersGetInjected() {
    let environment = environment();

    let renderer = share(FakeInjectableRenderer::default());
    environment.add_renderer("", renderer.clone(), 0).unwrap();

    // Trigger initialization
    environment.get_block_start_parsers().unwrap();

    assert!(renderer.both_were_injected());
}

#[test]
fn testInjectableInlineParsersGetInjected() {
    let environment = environment();

    let parser = share(FakeInjectableInlineParser::default());
    environment.add_inline_parser(parser.clone(), 0).unwrap();

    // Trigger initialization
    environment.get_block_start_parsers().unwrap();

    assert!(parser.both_were_injected());
}

#[test]
fn testInjectableDelimiterProcessorsGetInjected() {
    let environment = environment();

    let processor = share(FakeInjectableDelimiterProcessor::default());
    environment
        .add_delimiter_processor(processor.clone())
        .unwrap();

    // Trigger initialization
    environment.get_block_start_parsers().unwrap();

    assert!(processor.both_were_injected());
}

#[test]
fn testInjectableEventListenersGetInjected() {
    let environment = environment();

    // `[$listener1, 'doStuff']` and the invokable `$listener2`
    let listener1 = share(FakeEventListener::default());
    let listener2 = share(FakeEventListener::default());

    environment
        .add_event_listener_on(
            "",
            share(|_: &mut dyn EventInterface| Ok(())),
            &*listener1,
            0,
        )
        .unwrap();
    environment
        .add_event_listener_on(
            "",
            share(|_: &mut dyn EventInterface| Ok(())),
            &*listener2,
            0,
        )
        .unwrap();

    // Trigger initialization
    environment.get_block_start_parsers().unwrap();

    for listener in [&listener1, &listener2] {
        let injected = listener.get_environment().unwrap().upgrade().unwrap();
        assert!(EnvironmentRef::ptr_eq(&injected, &environment));
        assert!(listener.get_configuration().is_some());
    }
}

#[test]
fn testSkipLinesParserIncludedByDefault() {
    let environment = environment();

    let parsers = environment.get_block_start_parsers().unwrap();

    assert_eq!(parsers.len(), 1);
    assert!(
        parsers[0]
            .as_any()
            .is::<SkipLinesStartingWithLettersParser>()
    );
}

#[test]
fn testBlockParserPrioritization() {
    let environment = environment();

    let parser1: SharedBlockStartParser = share(MockBlockStartParser);
    let parser2: SharedBlockStartParser = share(MockBlockStartParser);
    let parser3: SharedBlockStartParser = share(MockBlockStartParser);

    environment
        .add_block_start_parser(parser1.clone(), 0)
        .unwrap();
    environment
        .add_block_start_parser(parser2.clone(), 500)
        .unwrap();
    environment
        .add_block_start_parser(parser3.clone(), 0)
        .unwrap();

    let parsers = environment.get_block_start_parsers().unwrap();

    assert!(SharedBlockStartParser::ptr_eq(&parsers[0], &parser2));
    assert!(
        parsers[1]
            .as_any()
            .is::<SkipLinesStartingWithLettersParser>()
    );
    assert!(SharedBlockStartParser::ptr_eq(&parsers[2], &parser1));
    assert!(SharedBlockStartParser::ptr_eq(&parsers[3], &parser3));
}

#[test]
fn testGetInlineParsersWithPrioritization() {
    let environment = environment();

    let parser1: SharedInlineParser = share(MockInlineParser);
    let parser2: SharedInlineParser = share(MockInlineParser);
    let parser3: SharedInlineParser = share(MockInlineParser);

    environment.add_inline_parser(parser1.clone(), 0).unwrap();
    environment.add_inline_parser(parser2.clone(), 50).unwrap();
    environment.add_inline_parser(parser3.clone(), 0).unwrap();

    let parsers = environment.get_inline_parsers().unwrap();

    assert!(SharedInlineParser::ptr_eq(&parsers[0], &parser2));
    assert!(SharedInlineParser::ptr_eq(&parsers[1], &parser1));
    assert!(SharedInlineParser::ptr_eq(&parsers[2], &parser3));
}

#[test]
fn testRendererPrioritization() {
    let environment = environment();

    let renderer1: SharedNodeRenderer = share(MockRenderer);
    let renderer2: SharedNodeRenderer = share(MockRenderer);
    let renderer3: SharedNodeRenderer = share(MockRenderer);

    environment
        .add_renderer("foo", renderer1.clone(), 0)
        .unwrap();
    environment
        .add_renderer("foo", renderer2.clone(), 50)
        .unwrap();
    environment
        .add_renderer("foo", renderer3.clone(), 0)
        .unwrap();

    let parsers = environment.get_renderers_for_class(&["foo"]).unwrap();

    assert!(SharedNodeRenderer::ptr_eq(&parsers[0], &renderer2));
    assert!(SharedNodeRenderer::ptr_eq(&parsers[1], &renderer1));
    assert!(SharedNodeRenderer::ptr_eq(&parsers[2], &renderer3));
}

#[test]
fn testEventDispatching() {
    let environment = environment();
    let mut event = FakeEvent::default();
    let address = ptr::from_ref(&event).addr();
    let is_event = move |e: &dyn EventInterface| ptr::from_ref(e).cast::<()>().addr() == address;

    let actual_order = share(RefCell::new(Vec::new()));

    let order = actual_order.clone();
    environment
        .add_event_listener(
            FAKE_EVENT,
            share(move |e: &mut dyn EventInterface| {
                assert!(is_event(e));
                order.borrow_mut().push('a');
                Ok(())
            }),
            0,
        )
        .unwrap();

    // Listeners on parent classes should also be called
    let order = actual_order.clone();
    environment
        .add_event_listener(
            FAKE_EVENT_PARENT,
            share(move |e: &mut dyn EventInterface| {
                assert!(is_event(e));
                order.borrow_mut().push('b');
                e.downcast_mut::<FakeEvent>().unwrap().propagation.stop();
                Ok(())
            }),
            0,
        )
        .unwrap();

    let order = actual_order.clone();
    environment
        .add_event_listener(
            FAKE_EVENT,
            share(move |e: &mut dyn EventInterface| {
                assert!(is_event(e));
                order.borrow_mut().push('c');
                Ok(())
            }),
            10,
        )
        .unwrap();

    environment
        .add_event_listener(
            FAKE_EVENT,
            share(|_: &mut dyn EventInterface| -> Result<()> {
                panic!("Propogation should have been stopped before here")
            }),
            0,
        )
        .unwrap();

    environment.dispatch(&mut event).unwrap();

    assert_eq!(*actual_order.borrow(), ['c', 'a', 'b']);
}

#[test]
fn testAddEventListenerFailsAfterInitialization() {
    let environment = environment();

    // Trigger initialization
    environment.dispatch(&mut FakeEvent::default()).unwrap();

    assert_error(
        environment.add_event_listener(
            ABSTRACT_EVENT,
            share(|_: &mut dyn EventInterface| Ok(())),
            0,
        ),
        ALREADY_INITIALIZED,
        "",
    );
}

/// The anonymous `EventDispatcherInterface` of
/// `testDispatchDelegatesToProvidedDispatcher()`.
struct ExternalDispatcher<T> {
    dispatchers_called: T,
}

impl<T: Deref<Target = RefCell<Vec<&'static str>>>> EventDispatcherInterface
    for ExternalDispatcher<T>
{
    fn dispatch(&self, _event: &mut dyn EventInterface) -> Result<()> {
        self.dispatchers_called.borrow_mut().push("external");
        Ok(())
    }
}

#[test]
fn testDispatchDelegatesToProvidedDispatcher() {
    let dispatchers_called = share(RefCell::new(Vec::new()));

    let environment = environment();

    let called = dispatchers_called.clone();
    environment
        .add_event_listener(
            FAKE_EVENT,
            share(move |_: &mut dyn EventInterface| {
                called.borrow_mut().push("THIS SHOULD NOT BE CALLED!");
                Ok(())
            }),
            0,
        )
        .unwrap();

    environment.set_event_dispatcher(share(ExternalDispatcher {
        dispatchers_called: dispatchers_called.clone(),
    }));

    environment.dispatch(&mut FakeEvent::default()).unwrap();

    assert_eq!(*dispatchers_called.borrow(), ["external"]);
}

#[test]
fn testNestedEventDispatchingDoesNotSkipListeners() {
    let environment = environment();
    let received = share(RefCell::new(Vec::new()));
    let outer = Cell::new(true);

    let weak = EnvironmentRef::downgrade(&environment);
    environment
        .add_event_listener(
            FAKE_EVENT,
            share(move |_: &mut dyn EventInterface| {
                if outer.replace(false) {
                    weak.upgrade()
                        .unwrap()
                        .dispatch(&mut FakeEvent::default())?;
                }
                Ok(())
            }),
            10,
        )
        .unwrap();

    let events = received.clone();
    environment
        .add_event_listener(
            FAKE_EVENT,
            share(move |event: &mut dyn EventInterface| {
                events
                    .borrow_mut()
                    .push(ptr::from_mut(event).cast::<()>().addr());
                Ok(())
            }),
            0,
        )
        .unwrap();

    let mut outer_event = FakeEvent::default();
    let outer_address = ptr::from_mut(&mut outer_event).addr();
    environment.dispatch(&mut outer_event).unwrap();

    let received = received.borrow();
    assert_eq!(received.len(), 2);
    assert_ne!(received[0], outer_address);
    assert_eq!(received[1], outer_address);
}

/// `$normalizer->normalize($text)` on the environment's normalizer object.
fn normalize(normalizer: &Object, text: &str) -> String {
    normalizer
        .downcast_ref::<NormalizerObject>()
        .unwrap()
        .with(|n| n.normalize(text, &PhpArray::new()))
        .unwrap()
}

/// `$environment->dispatch(new DocumentParsedEvent(new Document()))`.
fn dispatch_document_parsed(environment: &Environment) {
    let mut event = DocumentParsedEvent::new(Document::node(None));
    environment.dispatch(&mut event).unwrap();
}

fn slug_normalizer_environment(options: &str) -> EnvironmentRef {
    Environment::new(&json_array(&format!(r#"{{"slug_normalizer": {options}}}"#))).unwrap()
}

#[test]
fn testGetDefaultSlugNormalizer() {
    let environment = environment();
    let normalizer = environment.get_slug_normalizer().unwrap();

    assert_eq!(normalize(&normalizer, "Test"), "test");
    assert_eq!(normalize(&normalizer, "Test"), "test-1");
}

/// `createStub(TextNormalizerInterface::class)` whose `normalize()` returns
/// `foo`.
#[derive(Debug)]
struct StubNormalizer;

impl TextNormalizerInterface for StubNormalizer {
    fn normalize(&mut self, _text: &str, _context: &PhpArray) -> String {
        "foo".to_owned()
    }

    fn class(&self) -> &'static str {
        "Mock_TextNormalizerInterface"
    }
}

/// `['slug_normalizer' => ['instance' => $normalizer] + $options]`.
fn config_with_instance(instance: Value, options: &str) -> PhpArray {
    let mut slug_normalizer = json_array(options);
    slug_normalizer.insert("instance", instance);
    let mut config = PhpArray::new();
    config.insert("slug_normalizer", Value::Array(slug_normalizer));
    config
}

#[test]
fn testCustomSlugNormalizer() {
    let environment = Environment::new(&config_with_instance(
        Value::new_object(NormalizerObject::new(StubNormalizer)),
        "{}",
    ))
    .unwrap();

    let normalizer = environment.get_slug_normalizer().unwrap();
    assert_eq!(normalize(&normalizer, "Foo"), "foo");
    assert_eq!(normalize(&normalizer, "Foo"), "foo-1");
}

#[test]
fn testUniqueSlugNormalizerDisabled() {
    let environment = slug_normalizer_environment(r#"{"unique": false}"#);

    let normalizer = environment.get_slug_normalizer().unwrap();
    assert_eq!(normalize(&normalizer, "Foo"), "foo");
    assert_eq!(normalize(&normalizer, "Foo"), "foo");
    assert_eq!(normalize(&normalizer, "Foo"), "foo");
}

#[test]
fn testUniqueSlugNormalizerPerDocument() {
    let environment = slug_normalizer_environment(r#"{"unique": "document"}"#);

    let normalizer = environment.get_slug_normalizer().unwrap();
    assert_eq!(normalize(&normalizer, "Foo"), "foo");
    assert_eq!(normalize(&normalizer, "Foo"), "foo-1");
    assert_eq!(normalize(&normalizer, "Foo"), "foo-2");

    dispatch_document_parsed(&environment);

    assert_eq!(normalize(&normalizer, "Foo"), "foo");
    assert_eq!(normalize(&normalizer, "Foo"), "foo-1");
    assert_eq!(normalize(&normalizer, "Foo"), "foo-2");
}

#[test]
fn testUniqueSlugNormalizerPerEnvironment() {
    let environment = slug_normalizer_environment(r#"{"unique": "environment"}"#);

    let normalizer = environment.get_slug_normalizer().unwrap();
    assert_eq!(normalize(&normalizer, "Foo"), "foo");
    assert_eq!(normalize(&normalizer, "Foo"), "foo-1");
    assert_eq!(normalize(&normalizer, "Foo"), "foo-2");

    dispatch_document_parsed(&environment);

    assert_eq!(normalize(&normalizer, "Foo"), "foo-3");
    assert_eq!(normalize(&normalizer, "Foo"), "foo-4");
    assert_eq!(normalize(&normalizer, "Foo"), "foo-5");
}

#[test]
fn testUniqueSlugNormalizerWithReservedSlugs() {
    let environment = slug_normalizer_environment(r#"{"reserved": ["foo"]}"#);

    let normalizer = environment.get_slug_normalizer().unwrap();
    assert_eq!(normalize(&normalizer, "Foo"), "foo-1");
    assert_eq!(normalize(&normalizer, "Foo"), "foo-2");
    assert_eq!(normalize(&normalizer, "Bar"), "bar");

    dispatch_document_parsed(&environment);

    assert_eq!(normalize(&normalizer, "Foo"), "foo-1");
    assert_eq!(normalize(&normalizer, "Bar"), "bar");
}

#[test]
fn testReservedSlugsAreIgnoredWhenUniquenessIsDisabled() {
    let environment = slug_normalizer_environment(r#"{"unique": false, "reserved": ["foo"]}"#);

    let normalizer = environment.get_slug_normalizer().unwrap();
    assert_eq!(normalize(&normalizer, "Foo"), "foo");
    assert_eq!(normalize(&normalizer, "Foo"), "foo");
}

#[test]
fn testReservedSlugsAreIgnoredWhenCustomUniqueNormalizerIsProvided() {
    let instance = NormalizerObject::new(UniqueSlugNormalizer::new(
        Box::new(SlugNormalizer::default()),
        Vec::new(),
    ));
    let environment = Environment::new(&config_with_instance(
        Value::new_object(instance),
        r#"{"reserved": ["foo"]}"#,
    ))
    .unwrap();

    let normalizer = environment.get_slug_normalizer().unwrap();
    assert_eq!(normalize(&normalizer, "Foo"), "foo");
    assert_eq!(normalize(&normalizer, "Foo"), "foo-1");
}

#[test]
fn testReservedSlugsPerEnvironment() {
    let environment =
        slug_normalizer_environment(r#"{"unique": "environment", "reserved": ["foo"]}"#);

    let normalizer = environment.get_slug_normalizer().unwrap();
    assert_eq!(normalize(&normalizer, "Foo"), "foo-1");
    assert_eq!(normalize(&normalizer, "Foo"), "foo-2");

    dispatch_document_parsed(&environment);

    assert_eq!(normalize(&normalizer, "Foo"), "foo-3");
}

/// `createMock(UniqueSlugNormalizerInterface::class)`: counts the calls to
/// `clearHistory()` in `calls`.
#[derive(Debug)]
struct MockUniqueNormalizer {
    calls: &'static AtomicUsize,
}

impl TextNormalizerInterface for MockUniqueNormalizer {
    fn normalize(&mut self, _text: &str, _context: &PhpArray) -> String {
        String::new()
    }

    fn class(&self) -> &'static str {
        "Mock_UniqueSlugNormalizerInterface"
    }

    fn as_unique_mut(&mut self) -> Option<&mut dyn UniqueSlugNormalizerInterface> {
        Some(self)
    }
}

impl UniqueSlugNormalizerInterface for MockUniqueNormalizer {
    fn clear_history(&mut self) {
        self.calls.fetch_add(1, Ordering::SeqCst);
    }
}

#[test]
fn testCustomUniqueSlugNormalizerIsNotWrapped() {
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    let normalizer = Value::new_object(NormalizerObject::new(MockUniqueNormalizer {
        calls: &CALLS,
    }));

    let environment = Environment::new(&config_with_instance(normalizer.clone(), "{}")).unwrap();

    assert!(same_object(
        normalizer.as_object().unwrap(),
        &environment.get_slug_normalizer().unwrap()
    ));
}

#[test]
fn testCustomUniqueSlugNormalizerHistoryIsClearedPerDocument() {
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    let environment = Environment::new(&config_with_instance(
        Value::new_object(NormalizerObject::new(MockUniqueNormalizer {
            calls: &CALLS,
        })),
        r#"{"unique": "document"}"#,
    ))
    .unwrap();

    environment.get_slug_normalizer().unwrap();
    dispatch_document_parsed(&environment);

    assert_eq!(CALLS.load(Ordering::SeqCst), 1);
}

#[test]
fn testCustomUniqueSlugNormalizerHistoryIsNotClearedPerEnvironment() {
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    let environment = Environment::new(&config_with_instance(
        Value::new_object(NormalizerObject::new(MockUniqueNormalizer {
            calls: &CALLS,
        })),
        r#"{"unique": "environment"}"#,
    ))
    .unwrap();

    environment.get_slug_normalizer().unwrap();
    dispatch_document_parsed(&environment);

    assert_eq!(CALLS.load(Ordering::SeqCst), 0);
}

#[test]
fn testCreateCommonMarkEnvironment() {
    let environment =
        Environment::create_common_mark_environment(&json_array(r#"{"html_input": "escape"}"#))
            .unwrap();

    let extensions = environment.get_extensions();
    assert_eq!(extensions.len(), 1);
    assert!(extensions[0].as_any().is::<CommonMarkCoreExtension>());

    assert_eq!(
        environment.get_configuration().get("html_input").unwrap(),
        Value::from(html_filter::ESCAPE)
    );
}

#[test]
fn testCreateGFMEnvironment() {
    let environment =
        Environment::create_gfm_environment(&json_array(r#"{"html_input": "escape"}"#)).unwrap();

    let extensions = environment.get_extensions();
    assert_eq!(extensions.len(), 2);
    assert!(extensions[0].as_any().is::<CommonMarkCoreExtension>());
    assert!(
        extensions[1]
            .as_any()
            .is::<GithubFlavoredMarkdownExtension>()
    );

    assert_eq!(
        environment.get_configuration().get("html_input").unwrap(),
        Value::from(html_filter::ESCAPE)
    );
}
