//! Upstream: league/commonmark tests/unit/Extension/Mention/Generator/CallbackGeneratorTest.php

use commonmark::exception::{Error, Result};
use commonmark::extension::common_mark::node::inline::Emphasis;
use commonmark::extension::mention::Mention;
use commonmark::extension::mention::generator::{
    CallbackGenerator, CallbackResult, MentionGeneratorInterface,
};
use commonmark::node::Node;
use commonmark::node::inline::Text;
use php_value::Value;

fn generate(generator: &CallbackGenerator) -> Result<Option<Node>> {
    generator.generate_mention(&Mention::node("test", "@", "colinodell", None).unwrap())
}

fn assert_logic_exception(result: Result<Option<Node>>) {
    let error = result.unwrap_err();
    assert!(matches!(error, Error::Logic(_)), "{error:?}");
    assert!(error.is_instance_of("League\\CommonMark\\Exception\\LogicException"));
}

#[test]
fn testWithStringReturn() {
    let generator = CallbackGenerator::new(|mention| {
        let label = Mention::get_label(mention).unwrap_or_default();
        {
            let mut m = mention.downcast_mut::<Mention>().unwrap();
            // Stuff the three params into the URL just to prove we received
            // them all properly
            let url = format!(
                "https://www.example.com/{}/{}/{}",
                m.get_identifier(),
                label,
                m.get_prefix()
            );
            m.set_url(url);
        }
        // Change the label
        Mention::set_label(mention, "New Label")?;

        Ok(CallbackResult::Node(mention.clone()))
    });

    let mention = generate(&generator).unwrap().unwrap();

    assert_eq!(
        mention.downcast::<Mention>().unwrap().get_url(),
        "https://www.example.com/colinodell/@colinodell/@"
    );

    let label = mention.first_child().unwrap();
    assert!(label.is::<Text>());
    assert_eq!(label.literal().as_deref(), Some("New Label"));
}

#[test]
fn testWithNullReturn() {
    let generator = CallbackGenerator::new(|_mention| Ok(CallbackResult::Null));

    let mention = generate(&generator).unwrap();

    assert!(mention.is_none());
}

#[test]
fn testWithAbstractInlineReturn() {
    let emphasis = Emphasis::node(Some("_"));
    emphasis
        .append_child(&Text::node("[members only]"))
        .unwrap();

    let returned = emphasis.clone();
    let generator = CallbackGenerator::new(move |_mention| {
        // Pretend callback does some access logic to determine visibility.
        Ok(CallbackResult::Node(returned.clone()))
    });

    let mention = generate(&generator).unwrap().unwrap();

    assert!(emphasis.ptr_eq(&mention));

    let label = mention.first_child().unwrap();
    assert!(label.is::<Text>());
    assert_eq!(label.literal().as_deref(), Some("[members only]"));
}

#[test]
fn testWithNoUrlMentionReturn() {
    let generator = CallbackGenerator::new(|mention| {
        // This ensures that if the URL is not set, but the mention is
        // returned (which is inherited from AbstractInline, then an
        // exception is properly thrown.
        Ok(CallbackResult::Node(mention.clone()))
    });

    assert_logic_exception(generate(&generator));
}

#[test]
fn testWithNewMentionButNoUrlReturn() {
    let generator = CallbackGenerator::new(|_mention| {
        // Test what happens when returning a new mention without a URL
        Ok(CallbackResult::Node(Mention::node(
            "test", "@", "foo", None,
        )?))
    });

    assert_logic_exception(generate(&generator));
}

#[test]
fn testWithInvalidReturn() {
    let generator = CallbackGenerator::new(|_mention| {
        // something that is not a string or null
        Ok(CallbackResult::Value(Value::Array(
            php_value::PhpArray::new(),
        )))
    });

    assert_logic_exception(generate(&generator));
}
