//! Upstream: league/commonmark tests/unit/Extension/Attributes/Util/AttributesHelperTest.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};
use php2rs_league_commonmark::extension::attributes::{
    filter_attributes, merge_attributes, parse_attributes,
};
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::node::block::Paragraph;
use php2rs_league_commonmark::node::inline::Text;
use php2rs_league_commonmark::parser::Cursor;
use rstest::rstest;

use crate::support::json_array;

/// The entries of `array`, in order, to compare them as `assertSame()`
/// does.
fn pairs(array: &PhpArray) -> Vec<(String, Value)> {
    array
        .iter()
        .map(|(key, value)| {
            let key = match key {
                Key::Int(i) => i.to_string(),
                Key::Str(s) => s.to_string_lossy().into_owned(),
            };
            (key, value.clone())
        })
        .collect()
}

/// An array of string attributes.
fn strings(entries: &[(&str, &str)]) -> PhpArray {
    let mut array = PhpArray::new();
    for (key, value) in entries {
        array.insert(*key, Value::from(*value));
    }
    array
}

fn check_parse(input: &str, expected_result: &PhpArray, expected_remainder: &str) {
    let mut cursor = Cursor::new(input);
    assert_eq!(
        pairs(&parse_attributes(&mut cursor).unwrap()),
        pairs(expected_result),
        "{input:?}"
    );
    assert_eq!(cursor.get_remainder(), expected_remainder, "{input:?}");
}

#[rstest]
#[case("", "[]", "")]
#[case("{}", "[]", "{}")]
#[case("{ }", "[]", "{ }")]
// Examples with colons
#[case(r#"{:title="My Title"}"#, r#"{"title": "My Title"}"#, "")]
#[case(r#"{: title="My Title"}"#, r#"{"title": "My Title"}"#, "")]
#[case(r#"{:title="My Title" }"#, r#"{"title": "My Title"}"#, "")]
#[case(r#"{: title="My Title" }"#, r#"{"title": "My Title"}"#, "")]
#[case(r#"{:   title="My Title"  }"#, r#"{"title": "My Title"}"#, "")]
#[case("{: #custom-id }", r#"{"id": "custom-id"}"#, "")]
#[case("{: #custom-id #another-id }", r#"{"id": "another-id"}"#, "")]
#[case("{: .class1 .class2 }", r#"{"class": "class1 class2"}"#, "")]
#[case(
    r#"{: #custom-id .class1 .class2 title="My Title" disabled=true }"#,
    r#"{"id": "custom-id", "class": "class1 class2", "title": "My Title", "disabled": true}"#,
    ""
)]
#[case(
    r#"{: #custom-id .class1 .class2 title="My Title" disabled="disabled" }"#,
    r#"{"id": "custom-id", "class": "class1 class2", "title": "My Title", "disabled": "disabled"}"#,
    ""
)]
#[case("{:target=_blank}", r#"{"target": "_blank"}"#, "")]
#[case("{: target=_blank}", r#"{"target": "_blank"}"#, "")]
#[case("{: target=_blank }", r#"{"target": "_blank"}"#, "")]
#[case("{:   target=_blank   }", r#"{"target": "_blank"}"#, "")]
#[case("{: disabled=disabled}", r#"{"disabled": "disabled"}"#, "")]
// Examples without colons
#[case(r#"{title="My Title"}"#, r#"{"title": "My Title"}"#, "")]
#[case(r#"{ title="My Title"}"#, r#"{"title": "My Title"}"#, "")]
#[case(r#"{title="My Title" }"#, r#"{"title": "My Title"}"#, "")]
#[case(r#"{ title="My Title" }"#, r#"{"title": "My Title"}"#, "")]
#[case(r#"{   title="My Title"  }"#, r#"{"title": "My Title"}"#, "")]
#[case("{ #custom-id }", r#"{"id": "custom-id"}"#, "")]
#[case("{ #custom-id #another-id }", r#"{"id": "another-id"}"#, "")]
#[case("{ .class1 .class2 }", r#"{"class": "class1 class2"}"#, "")]
#[case(
    r#"{ #custom-id .class1 .class2 title="My Title" disabled=true }"#,
    r#"{"id": "custom-id", "class": "class1 class2", "title": "My Title", "disabled": true}"#,
    ""
)]
#[case(
    r#"{ #custom-id .class1 .class2 title="My Title" disabled="disabled" }"#,
    r#"{"id": "custom-id", "class": "class1 class2", "title": "My Title", "disabled": "disabled"}"#,
    ""
)]
#[case("{target=_blank}", r#"{"target": "_blank"}"#, "")]
#[case("{ target=_blank}", r#"{"target": "_blank"}"#, "")]
#[case("{target=_blank }", r#"{"target": "_blank"}"#, "")]
#[case("{   target=_blank   }", r#"{"target": "_blank"}"#, "")]
#[case("{disabled=disabled}", r#"{"disabled": "disabled"}"#, "")]
// Stuff at the beginning
#[case(" {: #custom-id }", r#"{"id": "custom-id"}"#, "")]
#[case("  {: #custom-id }", r#"{"id": "custom-id"}"#, "")]
#[case("   {: #custom-id }", r#"{"id": "custom-id"}"#, "")]
// Note that this method doesn't enforce indentation rules - that should be
// checked elsewhere
#[case("    {: #custom-id }", r#"{"id": "custom-id"}"#, "")]
#[case("      {: #custom-id }", r#"{"id": "custom-id"}"#, "")]
// Stuff on the end
#[case("{: #custom-id } ", r#"{"id": "custom-id"}"#, " ")]
// Note that this method doesn't abort if non-attribute things are found at
// the end - that should be checked elsewhere
#[case("{: #custom-id } foo", r#"{"id": "custom-id"}"#, " foo")]
#[case("{: #custom-id }.", r#"{"id": "custom-id"}"#, ".")]
// Missing curly brace on end
#[case("{: #custom-id", "[]", "{: #custom-id")]
// Two sets of attributes in one string - we stop after the first one
#[case("{: #id1 } {: #id2 }", r#"{"id": "id1"}"#, " {: #id2 }")]
// Curly braces inside of values
#[case(r#"{: data-json="{1,2,3}" }"#, r#"{"data-json": "{1,2,3}"}"#, "")]
#[case("{data-json={1,2,3}} test", r#"{"data-json": "{1,2,3}"}"#, " test")]
// In an unquoted value, a '}' ends the list unless another '}' follows in
// the same value
#[case("{a=b}}", r#"{"a": "b}"}"#, "")]
#[case("{a=b} }", r#"{"a": "b"}"#, " }")]
#[case("{a={1,2} #b}", r#"{"a": "{1,2"}"#, " #b}")]
#[case("{a=b}{c=d}", r#"{"a": "b"}"#, "{c=d}")]
// Malformed lists are left alone entirely
#[case("{.a =b}", "[]", "{.a =b}")]
#[case("{a=ba=b}", "[]", "{a=ba=b}")]
#[case("{:=b}", "[]", "{:=b}")]
// A bare `true` makes a boolean attribute, except for `class` and `id`
#[case("{x=true}", r#"{"x": true}"#, "")]
#[case("{x =true}", r#"{"x": true}"#, "")]
#[case("{x= true}", r#"{"x": "true"}"#, "")]
#[case(r#"{x="true"}"#, r#"{"x": "true"}"#, "")]
#[case("{x='true'}", r#"{"x": "true"}"#, "")]
#[case("{class=true}", r#"{"class": "true"}"#, "")]
#[case("{.a class=true}", r#"{"class": "a true"}"#, "")]
#[case("{class=true .a}", r#"{"class": "true a"}"#, "")]
#[case(r#"{class=true class="a"}"#, r#"{"class": "true a"}"#, "")]
#[case("{CLASS=true .a}", r#"{"class": "true a"}"#, "")]
#[case("{class =true}", r#"{"class": "true"}"#, "")]
#[case("{id=true}", r#"{"id": "true"}"#, "")]
#[case("{#a id=true}", r#"{"id": "true"}"#, "")]
#[case("{id=true #a}", r#"{"id": "a"}"#, "")]
// Names are lowercased, so ones differing only in case merge like repeated
// lowercase names
#[case("{REL=opener}", r#"{"rel": "opener"}"#, "")]
#[case("{Title=a title=b}", r#"{"title": "b"}"#, "")]
#[case("{title=a TITLE=b}", r#"{"title": "b"}"#, "")]
#[case("{ID=x #a}", r#"{"id": "a"}"#, "")]
#[case("{#a ID=x}", r#"{"id": "x"}"#, "")]
#[case("{ID=true}", r#"{"id": "true"}"#, "")]
#[case("{DISABLED=true}", r#"{"disabled": true}"#, "")]
#[case(r#"{Class=a .b CLASS="c d"}"#, r#"{"class": "a b c d"}"#, "")]
#[case("{Data-Foo_Bar:Baz.Q=V}", r#"{"data-foo_bar:baz.q": "V"}"#, "")]
// Whitespace around '=' doesn't affect quoting
#[case(r#"{x= "a b"}"#, r#"{"x": "a b"}"#, "")]
// Avoid mustache style templating language being parsed as attributes
#[case("{{ foo }}", "[]", "{{ foo }}")]
#[case(" {{ foo }}", "[]", " {{ foo }}")]
#[case("{ foo }}", "[]", "{ foo }}")]
// Issue 1071
#[case(
    "{.display-4.mt-5.mx-auto}",
    r#"{"class": "display-4 mt-5 mx-auto"}"#,
    ""
)]
fn testParseAttributes(
    #[case] input: &str,
    #[case] expected_result: &str,
    #[case] expected_remainder: &str,
) {
    check_parse(input, &json_array(expected_result), expected_remainder);
}

/// The cases of `dataForTestParseAttributes()` built with
/// `str_repeat()`, for `testParseAttributes`: lists are limited to 8192
/// bytes.
#[test]
fn parse_attributes_length_limit() {
    for (repeated, count, accepted) in [
        ("x", 8182, true),
        ("x", 8183, false),
        ("é", 4091, true),
        ("é", 4092, false),
    ] {
        let value = repeated.repeat(count);
        let input = format!("{{title=\"{value}\"}}");
        if accepted {
            check_parse(&input, &strings(&[("title", &value)]), "");
        } else {
            check_parse(&input, &PhpArray::new(), &input);
        }
    }
}

/// `FakeBlock1` / `FakeInline1` with `attributes`.
fn with_attributes(node: Node, id: &str, class: &str) -> Node {
    node.data_mut()
        .set(
            "attributes",
            Value::Array(strings(&[("id", id), ("class", class)])),
        )
        .unwrap();
    node
}

#[test]
fn testMergeAttributes() {
    let block = with_attributes(Node::new(Paragraph::default()), "block", "block");
    let inline = with_attributes(Text::node(""), "inline", "inline");
    let foo = || strings(&[("id", "foo"), ("class", "foo")]);

    let cases = [
        (PhpArray::new(), PhpArray::new(), PhpArray::new()),
        // The second set of attributes overrides the first one (for
        // matching keys)
        (
            json_array(r#"{"a": "1", "b": 1}"#),
            json_array(r#"{"a": "2", "c": 2}"#),
            json_array(r#"{"a": "2", "b": 1, "c": 2}"#),
        ),
        // Special handling for the class attribute
        (
            strings(&[("id", "foo"), ("class", "foo")]),
            strings(&[("id", "bar"), ("class", "bar")]),
            strings(&[("id", "bar"), ("class", "foo bar")]),
        ),
        (
            block.attributes(),
            foo(),
            strings(&[("id", "foo"), ("class", "block foo")]),
        ),
        (
            foo(),
            block.attributes(),
            strings(&[("id", "block"), ("class", "foo block")]),
        ),
        (
            inline.attributes(),
            foo(),
            strings(&[("id", "foo"), ("class", "inline foo")]),
        ),
        (
            foo(),
            inline.attributes(),
            strings(&[("id", "inline"), ("class", "foo inline")]),
        ),
        (
            block.attributes(),
            inline.attributes(),
            strings(&[("id", "inline"), ("class", "block inline")]),
        ),
        (
            inline.attributes(),
            block.attributes(),
            strings(&[("id", "block"), ("class", "inline block")]),
        ),
    ];

    for (a1, a2, expected) in cases {
        let mut actual = pairs(&merge_attributes(&a1, &a2));
        let mut expected = pairs(&expected);
        // assertEquals() ignores the order of the keys
        actual.sort_by(|a, b| a.0.cmp(&b.0));
        expected.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(actual, expected);
    }
}

#[test]
#[expect(clippy::too_many_lines, reason = "the cases of the PHP data provider")]
fn testFilterAttributes() {
    let xss = || {
        strings(&[
            ("id", "foo"),
            ("class", "bar"),
            ("onclick", "alert(\"XSS\")"),
            ("href", "javascript:alert(\"XSS\")"),
        ])
    };
    let mut cases: Vec<(PhpArray, Vec<&str>, bool, PhpArray)> = vec![
        // No allow list; unsafe links disallowed (default behavior)
        (
            xss(),
            vec![],
            false,
            strings(&[("id", "foo"), ("class", "bar")]),
        ),
        // No allow list; unsafe links allowed
        (
            xss(),
            vec![],
            true,
            strings(&[
                ("id", "foo"),
                ("class", "bar"),
                ("href", "javascript:alert(\"XSS\")"),
            ]),
        ),
        // Allow list; unsafe links disallowed
        (
            xss(),
            vec!["id", "onclick", "href"],
            false,
            strings(&[("id", "foo"), ("onclick", "alert(\"XSS\")")]),
        ),
        // Allow list; unsafe links allowed
        (
            xss(),
            vec!["id", "onclick", "href"],
            true,
            strings(&[
                ("id", "foo"),
                ("onclick", "alert(\"XSS\")"),
                ("href", "javascript:alert(\"XSS\")"),
            ]),
        ),
        // Allow list blocks all
        (
            strings(&[("id", "foo"), ("class", "<script>alert(\"XSS\")</script>")]),
            vec!["style"],
            false,
            PhpArray::new(),
        ),
        // Can't use weird casing to bypass allowlist or 'on*' restriction
        (
            strings(&[("ID", "foo"), ("oNcLiCk", "alert(\"XSS\")")]),
            vec!["id", "class"],
            false,
            strings(&[("ID", "foo")]),
        ),
        (
            strings(&[
                ("id", "foo"),
                ("oNcLiCk", "alert(\"XSS\")"),
                ("HREF", "javascript:alert(1)"),
                ("Src", "javascript:alert(1)"),
            ]),
            vec![],
            false,
            strings(&[("id", "foo")]),
        ),
        // The allow list is case-insensitive
        (
            strings(&[
                ("id", "foo"),
                ("class", "bar"),
                ("title", "baz"),
                ("data-x", "1"),
            ]),
            vec!["ID", "Class", "DATA-X"],
            false,
            strings(&[("id", "foo"), ("class", "bar"), ("data-x", "1")]),
        ),
    ];

    // Can't use control characters within the scheme to bypass the unsafe
    // link check
    for url in [
        "java\tscript:alert(1)",
        "java\nscript:alert(1)",
        "java\rscript:alert(1)",
        "\x01javascript:alert(1)",
    ] {
        cases.push((
            strings(&[("id", "foo"), ("href", url)]),
            vec![],
            false,
            strings(&[("id", "foo")]),
        ));

        cases.push((
            strings(&[("id", "foo"), ("src", url)]),
            vec!["id", "src"],
            false,
            strings(&[("id", "foo")]),
        ));
    }

    // Can't pad the name with bytes browsers treat as whitespace to bypass
    // either check. A browser reads "\x0Conclick" as a genuine onclick and
    // "\x0Chref" as a genuine href.
    for name in ["\x0Conclick", "onclick\x0C", "\x0Bonclick", " onclick"] {
        cases.push((
            strings(&[("id", "foo"), (name, "alert(1)")]),
            vec![],
            false,
            strings(&[("id", "foo")]),
        ));
    }

    for name in ["\x0Chref", "href\x0C"] {
        cases.push((
            strings(&[("id", "foo"), (name, "javascript:alert(1)")]),
            vec![],
            false,
            strings(&[("id", "foo")]),
        ));
    }

    for (attributes, allow_list, allow_unsafe_links, expected) in cases {
        let allow_list: Vec<String> = allow_list.into_iter().map(str::to_owned).collect();
        assert_eq!(
            pairs(&filter_attributes(&attributes, &allow_list, allow_unsafe_links).unwrap()),
            pairs(&expected),
            "{attributes:?}"
        );
    }
}
