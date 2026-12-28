//! Upstream: league/commonmark tests/unit/Extension/Mention/Generator/CallbackGeneratorTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_league_commonmark::exception::{Error, Result};
use php2rs_league_commonmark::extension::common_mark::node::inline::Emphasis;
use php2rs_league_commonmark::extension::mention::Mention;
use php2rs_league_commonmark::extension::mention::generator::{
    CallbackGenerator, CallbackResult, MentionGeneratorInterface,
};
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::node::inline::Text;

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
        Ok(CallbackResult::Value(Value::Array(PhpArray::new())))
    });

    assert_logic_exception(generate(&generator));
}
