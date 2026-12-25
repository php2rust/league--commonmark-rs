//! Upstream: league/commonmark tests/unit/Util/HtmlElementTest.php

use php2rs_league_commonmark::util::html_element::{AttributeValue, Closing, Html, HtmlElement};

/// An attribute list, as `new HtmlElement()` takes it.
fn attrs(list: &[(&str, AttributeValue)]) -> Vec<(String, AttributeValue)> {
    list.iter()
        .map(|(k, v)| ((*k).to_owned(), v.clone()))
        .collect()
}

fn str_value(value: &str) -> AttributeValue {
    AttributeValue::from(value)
}

#[test]
fn testConstructorOneArgument() {
    let p = HtmlElement::tag("p");
    assert_eq!(p.get_tag_name(), "p");
    assert_eq!(p.get_all_attributes(), &[]);
    assert_eq!(p.get_contents(), &Html::empty());
}

#[test]
fn testConstructorTwoArguments() {
    let img = HtmlElement::new(
        "img",
        attrs(&[("src", str_value("foo.jpg"))]),
        Html::empty(),
        Closing::Normal,
    );
    assert_eq!(img.get_tag_name(), "img");
    assert_eq!(img.get_all_attributes().len(), 1);
    assert_eq!(img.get_attribute("src"), Some(&str_value("foo.jpg")));
    assert_eq!(img.get_contents(), &Html::empty());
}

#[test]
fn testConstructorThreeArguments() {
    let li = HtmlElement::new(
        "li",
        attrs(&[("class", str_value("odd"))]),
        "Foo",
        Closing::Normal,
    );
    assert_eq!(li.get_tag_name(), "li");
    assert_eq!(li.get_all_attributes().len(), 1);
    assert_eq!(li.get_attribute("class"), Some(&str_value("odd")));
    assert_eq!(li.get_contents_as_string(), "Foo");
}

#[test]
fn testNonSelfClosingElement() {
    let p = HtmlElement::new("p", [], "", Closing::Normal);
    assert_eq!(p.to_string(), "<p></p>");
}

#[test]
fn testSelfClosingElement() {
    let hr = HtmlElement::new("hr", [], "", Closing::SelfClosing);
    assert_eq!(hr.to_string(), "<hr />");
}

#[test]
fn testGetSetExistingAttribute() {
    let mut p = HtmlElement::new(
        "p",
        attrs(&[("class", str_value("foo"))]),
        "",
        Closing::Normal,
    );
    assert_eq!(p.get_all_attributes().len(), 1);
    assert_eq!(p.get_attribute("class"), Some(&str_value("foo")));
    p.set_attribute("class", "bar");
    assert_eq!(p.get_all_attributes().len(), 1);
    assert_eq!(p.get_attribute("class"), Some(&str_value("bar")));
}

#[test]
fn testGetSetNonExistingAttribute() {
    let mut p = HtmlElement::new(
        "p",
        attrs(&[("class", str_value("foo"))]),
        "",
        Closing::Normal,
    );
    assert_eq!(p.get_all_attributes().len(), 1);
    assert_eq!(p.get_attribute("id"), None);
    p.set_attribute("id", "bar");
    assert_eq!(p.get_all_attributes().len(), 2);
    assert_eq!(p.get_attribute("id"), Some(&str_value("bar")));
    assert_eq!(p.get_attribute("class"), Some(&str_value("foo")));
}

#[test]
fn testGetSetAttributeWithStringAndArrayValues() {
    let mut p = HtmlElement::new(
        "p",
        attrs(&[("class", AttributeValue::from(&["foo", "bar"][..]))]),
        "",
        Closing::Normal,
    );
    assert_eq!(p.get_all_attributes().len(), 1);
    assert_eq!(p.get_attribute("class"), Some(&str_value("foo bar")));
    p.set_attribute("class", "baz");
    assert_eq!(p.get_attribute("class"), Some(&str_value("baz")));
    p.set_attribute("class", &["foo", "bar", "baz"][..]);
    assert_eq!(p.get_attribute("class"), Some(&str_value("foo bar baz")));
    p.set_attribute("class", "foo bar");
    assert_eq!(p.get_attribute("class"), Some(&str_value("foo bar")));
}

#[test]
fn testAttributesWithArrayValues() {
    let mut p = HtmlElement::new(
        "p",
        attrs(&[("class", AttributeValue::from(&["a", "b", "a"][..]))]),
        "",
        Closing::Normal,
    );
    assert_eq!(p.get_all_attributes().len(), 1);
    assert_eq!(p.get_attribute("class"), Some(&str_value("a b")));
    assert_eq!(p.to_string(), r#"<p class="a b"></p>"#);

    p.set_attribute("class", &["foo", "bar", "foo"][..]);
    assert_eq!(p.get_attribute("class"), Some(&str_value("foo bar")));
    assert_eq!(p.to_string(), r#"<p class="foo bar"></p>"#);

    // String attribute values do not have duplicate values removed
    p.set_attribute("class", "x y z x a");
    assert_eq!(p.get_attribute("class"), Some(&str_value("x y z x a")));
    assert_eq!(p.to_string(), r#"<p class="x y z x a"></p>"#);
}

#[test]
fn testAttributesWithBooleanTrueValues() {
    let mut checkbox = HtmlElement::new(
        "input",
        attrs(&[
            ("type", str_value("checkbox")),
            ("checked", AttributeValue::from(true)),
        ]),
        "",
        Closing::SelfClosing,
    );
    assert_eq!(checkbox.to_string(), r#"<input type="checkbox" checked>"#);
    checkbox.set_attribute("checked", false);
    assert_eq!(checkbox.to_string(), r#"<input type="checkbox">"#);
    checkbox.set_attribute("checked", true);
    assert_eq!(checkbox.to_string(), r#"<input type="checkbox" checked>"#);
    checkbox.set_attribute("disabled", true); // implicitly true
    assert_eq!(
        checkbox.to_string(),
        r#"<input type="checkbox" checked disabled>"#
    );
}

#[test]
fn testToString() {
    let img = HtmlElement::new("img", [], "", Closing::SelfClosing);
    let p = HtmlElement::tag("p");
    let mut div = HtmlElement::tag("div");
    div.set_contents(vec![Html::from(p), Html::from(img)]);

    assert_eq!(div.get_contents_as_string(), "<p></p><img />");
    assert_eq!(div.to_string(), "<div><p></p><img /></div>");
}

#[test]
fn testToStringWithUnescapedAttribute() {
    let element = HtmlElement::new(
        "p",
        attrs(&[
            ("id", str_value("foo")),
            (
                "class",
                str_value(r#"test" onclick="javascript:doBadThings();"#),
            ),
        ]),
        "click me",
        Closing::Normal,
    );
    assert_eq!(
        element.to_string(),
        r#"<p id="foo" class="test&quot; onclick=&quot;javascript:doBadThings();">click me</p>"#
    );
}

/// `null` contents are `''` (`Html::empty()`).
#[test]
fn testNullContentConstructor() {
    let img = HtmlElement::new("img", [], Html::empty(), Closing::Normal);
    assert!(img.get_contents().is_empty_string());
}

#[test]
fn testNullContentSetter() {
    let mut img = HtmlElement::tag("img");
    img.set_contents(Html::empty());
    assert!(img.get_contents().is_empty_string());
}

#[test]
fn testRegressionWith0NotBeingRendered() {
    let mut element = HtmlElement::tag("em");
    element.set_contents("0");
    assert_eq!(element.get_contents_as_string(), "0");

    let element = HtmlElement::new("em", [], "0", Closing::Normal);
    assert_eq!(element.get_contents_as_string(), "0");
}
