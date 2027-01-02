//! Upstream: league/commonmark tests/unit/Extension/HeadingPermalink/HeadingPermalinkProcessorTest.php

use php2rs_compatibility_tools::value::object::Closure;
use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_league_commonmark::environment::{Environment, EnvironmentRef};
use php2rs_league_commonmark::event::DocumentParsedEvent;
use php2rs_league_commonmark::extension::common_mark::node::block::Heading;
use php2rs_league_commonmark::extension::heading_permalink::{
    HeadingPermalink, HeadingPermalinkExtension, HeadingPermalinkProcessor,
};
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::node::block::Document;
use php2rs_league_commonmark::node::inline::Text;
use php2rs_league_commonmark::normalizer::{NormalizerObject, TextNormalizerInterface};
use php2rs_league_commonmark::share;

use crate::support::{json, json_array};

/// `createEnvironment($values)`.
fn create_environment(values: &PhpArray) -> EnvironmentRef {
    let environment = Environment::new(values).unwrap();
    environment
        .add_extension(share(HeadingPermalinkExtension))
        .unwrap();
    environment
}

/// A heading of level 1 with the text `text`, appended to `document`.
fn heading(document: &Node, text: &str) -> Node {
    let heading = Heading::node(1);
    document.append_child(&heading).unwrap();
    heading.append_child(&Text::node(text)).unwrap();
    heading
}

/// The slug of the first child of `heading`, a `HeadingPermalink`.
fn slug(heading: &Node) -> String {
    let heading_link = heading.first_child().unwrap();
    let permalink = heading_link.downcast::<HeadingPermalink>().unwrap();
    permalink.get_slug().to_owned()
}

/// `['slug_normalizer' => ['instance' => $instance]]`.
fn config_with_instance(instance: Value) -> PhpArray {
    let mut slug_normalizer = PhpArray::new();
    slug_normalizer.insert("instance", instance);
    let mut config = PhpArray::new();
    config.insert("slug_normalizer", Value::Array(slug_normalizer));
    config
}

#[test]
fn testUsesDefaultSlugNormalizer() {
    let processor = HeadingPermalinkProcessor::default();
    processor
        .set_environment_ref(&create_environment(&PhpArray::new()))
        .unwrap();

    let document = Document::node(None);
    let heading = heading(&document, "Test Heading");

    let event = DocumentParsedEvent::new(document);
    processor.invoke(&event).unwrap();

    assert_eq!(slug(&heading), "test-heading");
}

#[test]
fn testUsesSlugTextFromNodes() {
    let processor = HeadingPermalinkProcessor::default();
    processor
        .set_environment_ref(&create_environment(&PhpArray::new()))
        .unwrap();

    let document = Document::node(None);
    let heading = heading(&document, "Hello ");
    let text = Text::node("🌍");
    heading.append_child(&text).unwrap();
    text.data_mut()
        .set("heading_permalink/slug_text", Value::from("World"))
        .unwrap();

    processor
        .invoke(&DocumentParsedEvent::new(document))
        .unwrap();

    assert_eq!(slug(&heading), "hello-world");
    assert_eq!(text.literal().as_deref(), Some("🌍"));
}

/// The anonymous `TextNormalizerInterface` of
/// `testCustomSlugNormalizerOption`.
#[derive(Debug)]
struct OverridingSlugNormalizer;

impl TextNormalizerInterface for OverridingSlugNormalizer {
    fn normalize(&mut self, _text: &str, _context: &PhpArray) -> String {
        "slug-via-config".to_owned()
    }

    fn class(&self) -> &'static str {
        "TextNormalizerInterface@anonymous"
    }
}

#[test]
fn testCustomSlugNormalizerOption() {
    let processor = HeadingPermalinkProcessor::default();

    let overriding_slug_normalizer =
        Value::new_object(NormalizerObject::new(OverridingSlugNormalizer));

    processor
        .set_environment_ref(&create_environment(&config_with_instance(
            overriding_slug_normalizer,
        )))
        .unwrap();

    let document = Document::node(None);
    let heading = heading(&document, "Test Heading");

    let event = DocumentParsedEvent::new(document);
    processor.invoke(&event).unwrap();

    assert_eq!(slug(&heading), "slug-via-config");
}

#[test]
fn testInvalidSlugNormalizerOption() {
    let processor = HeadingPermalinkProcessor::default();
    let instance = Closure::object(|text| Value::from(format!("{:?}", text.first())));
    // expectException(InvalidConfigurationException::class) also accepts
    // its subclass ValidationException.
    let error = processor
        .set_environment_ref(&create_environment(&config_with_instance(instance)))
        .unwrap_err();
    assert!(
        error.is_instance_of("League\\Config\\Exception\\InvalidConfigurationException"),
        "{error:?}"
    );
}

#[test]
fn testDuplicateSlugsAreMadeUnique() {
    let processor = HeadingPermalinkProcessor::default();
    processor
        .set_environment_ref(&create_environment(&PhpArray::new()))
        .unwrap();

    let document = Document::node(None);
    let heading1 = heading(&document, "Test Heading");
    let heading2 = heading(&document, "Test Heading");
    let heading3 = heading(&document, "Test Heading 1");
    let heading4 = heading(&document, "Test Heading");

    let event = DocumentParsedEvent::new(document);
    processor.invoke(&event).unwrap();

    assert_eq!(slug(&heading1), "test-heading");
    assert_eq!(slug(&heading2), "test-heading-1");
    assert_eq!(slug(&heading3), "test-heading-1-1");
    assert_eq!(slug(&heading4), "test-heading-2");
}

#[test]
fn testExistingIdIsOnlyReusedWhenItIsANonEmptyString() {
    // dataForTestExistingIdIsOnlyReusedWhenItIsANonEmptyString()
    let cases = [
        (r#""custom""#, "custom"),
        (r#""""#, "test-heading"),
        ("true", "test-heading"),
        ("5", "test-heading"),
        (r#"["a"]"#, "test-heading"),
    ];
    for (existing_id, expected_slug) in cases {
        let processor = HeadingPermalinkProcessor::default();
        processor
            .set_environment_ref(&create_environment(&json_array(
                r#"{"heading_permalink": {"apply_id_to_heading": true, "id_prefix": ""}}"#,
            )))
            .unwrap();

        let document = Document::node(None);
        let heading = heading(&document, "Test Heading");
        heading
            .data_mut()
            .set("attributes/id", json(existing_id))
            .unwrap();

        processor
            .invoke(&DocumentParsedEvent::new(document))
            .unwrap();

        assert_eq!(slug(&heading), expected_slug, "{existing_id}");
        assert_eq!(
            heading.data().get("attributes/id").unwrap(),
            Value::from(expected_slug),
            "{existing_id}"
        );
    }
}
