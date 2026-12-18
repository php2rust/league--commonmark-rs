//! Upstream: league/commonmark tests/unit/Extension/Attributes/Event/AttributesListenerTest.php

use commonmark::converter::MarkdownConverter;
use commonmark::environment::Environment;
use commonmark::event::{DOCUMENT_PARSED_EVENT, DocumentParsedEvent, EventInterface};
use commonmark::extension::attributes::AttributesExtension;
use commonmark::extension::common_mark::CommonMarkCoreExtension;
use commonmark::node::block::Paragraph;
use commonmark::share;
use php_value::{PhpArray, Value};

use crate::support::{convert, trim};

/// A class value another extension already placed on the node takes part
/// in the merges, and one holding no classes at all must leave the node
/// without a class rather than with an empty one.
fn check(markdown: &str, seeded_class: &Value, expected: &str) {
    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    let seeded_class = seeded_class.clone();
    environment
        .add_event_listener(
            DOCUMENT_PARSED_EVENT,
            share(move |event: &mut dyn EventInterface| {
                let Some(event) = event.downcast_mut::<DocumentParsedEvent>() else {
                    return Ok(());
                };
                for node in event.get_document().iterator(0) {
                    if node.is::<Paragraph>() {
                        let mut attributes = PhpArray::new();
                        attributes.insert("class", seeded_class.clone());
                        attributes.insert("data-x", Value::from("y"));
                        node.data_mut()
                            .set("attributes", Value::Array(attributes))?;
                    }
                }
                Ok(())
            }),
            100,
        )
        .unwrap();
    environment
        .add_extension(share(AttributesExtension))
        .unwrap();

    let converter = MarkdownConverter::new(environment);
    assert_eq!(
        trim(&convert(&converter, markdown)),
        expected,
        "{markdown:?}"
    );
}

#[test]
fn testSeededClassWithoutAnyClasses() {
    for class in [
        Value::from(""),
        Value::from("  "),
        Value::Array(PhpArray::new()),
    ] {
        // nothing else contributes a class
        check("para {#z}", &class, "<p data-x=\"y\" id=\"z\">para</p>");
        // a later attribute contributes one
        check("para {.c}", &class, "<p data-x=\"y\" class=\"c\">para</p>");
        // an earlier attribute contributes one
        check("{#i}\npara", &class, "<p id=\"i\" data-x=\"y\">para</p>");
    }

    // A value which is not a string or array still contributes to the list,
    // and so does create it
    check(
        "para {#z}",
        &Value::Int(0),
        "<p class=\"0\" data-x=\"y\" id=\"z\">para</p>",
    );
}
