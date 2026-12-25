//! Upstream: league/commonmark tests/unit/Extension/Mention/MentionTest.php

use php2rs_league_commonmark::extension::mention::Mention;
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::node::inline::Text;

fn getter<T>(mention: &Node, f: impl FnOnce(&Mention) -> T) -> T {
    f(&mention.downcast::<Mention>().unwrap())
}

#[test]
fn testConstructorAndGetters() {
    let mention = Mention::node("test", "@", "colinodell", None).unwrap();

    assert_eq!(getter(&mention, |m| m.get_name().to_owned()), "test");
    assert_eq!(getter(&mention, |m| m.get_prefix().to_owned()), "@");
    assert_eq!(
        getter(&mention, |m| m.get_identifier().to_owned()),
        "colinodell"
    );
    assert_eq!(Mention::get_label(&mention).as_deref(), Some("@colinodell"));
    assert_eq!(getter(&mention, |m| m.get_url().to_owned()), "");

    assert_eq!(mention.children().len(), 1);
    let child = mention.first_child().unwrap();
    assert!(child.is::<Text>());
    assert_eq!(child.literal().as_deref(), Some("@colinodell"));
}

#[test]
fn testConstructorAndGettersWithCustomLabel() {
    let mention = Mention::node("test", "#", "123", Some("Issue #123")).unwrap();

    assert_eq!(getter(&mention, |m| m.get_prefix().to_owned()), "#");
    assert_eq!(getter(&mention, |m| m.get_identifier().to_owned()), "123");
    assert_eq!(Mention::get_label(&mention).as_deref(), Some("Issue #123"));
    assert_eq!(getter(&mention, |m| m.get_url().to_owned()), "");

    assert_eq!(mention.children().len(), 1);
    let child = mention.first_child().unwrap();
    assert!(child.is::<Text>());
    assert_eq!(child.literal().as_deref(), Some("Issue #123"));
}

#[test]
fn testSetUrl() {
    let mention = Mention::node("test", "@", "colinodell", None).unwrap();
    mention
        .downcast_mut::<Mention>()
        .unwrap()
        .set_url("https://www.twitter.com/colinodell");

    assert_eq!(
        getter(&mention, |m| m.get_url().to_owned()),
        "https://www.twitter.com/colinodell"
    );
}

#[test]
fn testSetLabel() {
    let mention = Mention::node("test", "@", "colinodell", None).unwrap();

    assert_eq!(Mention::get_label(&mention).as_deref(), Some("@colinodell"));

    assert_eq!(mention.children().len(), 1);
    let child = mention.first_child().unwrap();
    assert!(child.is::<Text>());
    assert_eq!(child.literal().as_deref(), Some("@colinodell"));

    Mention::set_label(&mention, "Colin O'Dell").unwrap();

    assert_eq!(
        Mention::get_label(&mention).as_deref(),
        Some("Colin O'Dell")
    );

    assert_eq!(mention.children().len(), 1);
    let child2 = mention.first_child().unwrap();
    assert!(child2.is::<Text>());
    assert_eq!(child2.literal().as_deref(), Some("Colin O'Dell"));

    assert!(child.ptr_eq(&child2));
}

#[test]
fn testLabelFunctionsWhenLabelDetached() {
    let mention = Mention::node("test", "@", "colinodell", None).unwrap();

    assert_eq!(Mention::get_label(&mention).as_deref(), Some("@colinodell"));

    mention.detach_children();
    assert_eq!(mention.children().len(), 0);
    assert_eq!(Mention::get_label(&mention), None);

    Mention::set_label(&mention, "Colin O'Dell").unwrap();

    assert_eq!(
        Mention::get_label(&mention).as_deref(),
        Some("Colin O'Dell")
    );

    assert_eq!(mention.children().len(), 1);
    let child = mention.first_child().unwrap();
    assert!(child.is::<Text>());
    assert_eq!(child.literal().as_deref(), Some("Colin O'Dell"));
}
