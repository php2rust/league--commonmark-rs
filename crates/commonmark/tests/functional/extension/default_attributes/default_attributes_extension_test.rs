//! Upstream: league/commonmark tests/functional/Extension/DefaultAttributes/DefaultAttributesExtensionTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::Environment;
use php2rs_league_commonmark::event::{
    DOCUMENT_PARSED_EVENT, DocumentParsedEvent, EventInterface, Listener,
};
use php2rs_league_commonmark::exception::Result;
use php2rs_league_commonmark::extension::attributes::AttributesExtension;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::common_mark::node::block::{
    BLOCK_QUOTE, FENCED_CODE, HEADING, Heading,
};
use php2rs_league_commonmark::extension::common_mark::node::inline::{IMAGE, LINK};
use php2rs_league_commonmark::extension::default_attributes::{
    Callback, DefaultAttributesExtension,
};
use php2rs_league_commonmark::extension::heading_permalink::{
    HEADING_PERMALINK, HeadingPermalink, HeadingPermalinkExtension,
};
use php2rs_league_commonmark::extension::table::TableExtension;
use php2rs_league_commonmark::extension::table::node::TABLE;
use php2rs_league_commonmark::extension::table_of_contents::{
    TABLE_OF_CONTENTS, TableOfContentsExtension,
};
use php2rs_league_commonmark::node::block::PARAGRAPH;
use php2rs_league_commonmark::share;
use rstest::rstest;

use super::attribute_callbacks::{self, CLASS};
use crate::support::{convert, json};

const LINK_MARKDOWN: &str = "[league/commonmark](https://commonmark.thephpleague.com)";

/// An array of string keys and values.
fn array<'a>(entries: impl IntoIterator<Item = (&'a str, Value)>) -> PhpArray {
    let mut array = PhpArray::new();
    for (key, value) in entries {
        array.insert(key, value);
    }
    array
}

/// A list of strings.
fn list(values: &[&str]) -> Value {
    Value::Array(PhpArray::list(values.iter().map(|v| Value::from(*v))))
}

/// `rtrim($converter->convert($markdown)->getContent())` with the given
/// extensions after the CommonMark core one.
fn converted(config: &PhpArray, with_table: bool, markdown: &str) -> Result<String> {
    let environment = Environment::new(config)?;
    environment.add_extension(share(CommonMarkCoreExtension))?;
    if with_table {
        environment.add_extension(share(TableExtension))?;
    }
    environment.add_extension(share(DefaultAttributesExtension))?;
    let converter = MarkdownConverter::new(environment);

    Ok(converter
        .convert(markdown)?
        .get_content()
        .trim_end()
        .to_owned())
}

#[test]
fn testExample() {
    for (i, (markdown, config, expected_html)) in provide_test_cases().into_iter().enumerate() {
        assert_eq!(
            converted(&config, true, &markdown).unwrap(),
            expected_html,
            "case {i}"
        );
    }
}

/// The order of the attributes and the default attributes extensions.
type ExtensionOrder = fn(&Environment) -> Result<()>;

/// `[new AttributesExtension(), new DefaultAttributesExtension()]`.
fn attributes_first(environment: &Environment) -> Result<()> {
    environment.add_extension(share(AttributesExtension))?;
    environment.add_extension(share(DefaultAttributesExtension))?;
    Ok(())
}

/// `[new DefaultAttributesExtension(), new AttributesExtension()]`.
fn default_attributes_first(environment: &Environment) -> Result<()> {
    environment.add_extension(share(DefaultAttributesExtension))?;
    environment.add_extension(share(AttributesExtension))?;
    Ok(())
}

/// `convertWithExtensions($extensions, $markdown, $defaultAttributes, $allow,
/// $listener)`.
fn convert_with_extensions(
    extensions: ExtensionOrder,
    markdown: &str,
    default_attributes: PhpArray,
    allow: &[&str],
    listener: Option<Listener>,
) -> String {
    let environment = Environment::new(&array([
        ("attributes", Value::Array(array([("allow", list(allow))]))),
        (
            "default_attributes",
            Value::Array(array([("attributes", Value::Array(default_attributes))])),
        ),
    ]))
    .unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    extensions(&environment).unwrap();

    if let Some(listener) = listener {
        environment
            .add_event_listener(DOCUMENT_PARSED_EVENT, listener, -10)
            .unwrap();
    }

    convert(&MarkdownConverter::new(environment), markdown)
        .trim_end()
        .to_owned()
}

#[rstest]
#[case::attributes_first(attributes_first)]
#[case::default_attributes_first(default_attributes_first)]
fn testAttributesFromMarkdownWinOverDefaults(#[case] extensions: ExtensionOrder) {
    let markdown = "# Title {#mine}\n\n{#above .mine}\n## Subtitle\n\n![](hero.jpg){.hero loading=eager}\n\n[link](/url){target=_self}";

    let expected_html = r#"<h1 id="mine" class="heading">Title</h1>
<h2 class="mine heading" id="above">Subtitle</h2>
<p><img class="hero img" loading="eager" decoding="async" src="hero.jpg" alt="" /></p>
<p><a target="_self" href="/url">link</a></p>"#;

    let defaults = array([
        (
            HEADING,
            Value::Array(array([
                ("class", Value::from("heading")),
                ("id", Value::from("default")),
            ])),
        ),
        (
            IMAGE,
            Value::Array(array([
                ("class", Value::from("img")),
                ("decoding", Value::from("async")),
                ("loading", Value::from("lazy")),
            ])),
        ),
        (
            LINK,
            Value::Array(array([(
                "target",
                Callback::closure(|_| Ok(Value::from("_blank"))).into_value(),
            )])),
        ),
    ]);

    assert_eq!(
        convert_with_extensions(extensions, markdown, defaults, &[], None),
        expected_html
    );
}

#[rstest]
#[case::attributes_first(attributes_first)]
#[case::default_attributes_first(default_attributes_first)]
fn testAllowListAppliesToMarkdownButNotToDefaults(#[case] extensions: ExtensionOrder) {
    let defaults = array([(
        LINK,
        Value::Array(array([("rel", Value::from("nofollow"))])),
    )]);

    assert_eq!(
        convert_with_extensions(
            extensions,
            "[link](/url){.mine rel=author}",
            defaults,
            &["class"],
            None
        ),
        "<p><a class=\"mine\" rel=\"nofollow\" href=\"/url\">link</a></p>"
    );
}

/// Attribute lists are nodes of their own until the Attributes extension has processed them.
#[rstest]
#[case::attributes_first(attributes_first)]
#[case::default_attributes_first(default_attributes_first)]
fn testCallbacksSeeAttributesFromMarkdownButNoAttributeNodes(#[case] extensions: ExtensionOrder) {
    let class = Callback::closure(|node| {
        let after_heading = node.previous().is_some_and(|node| node.is::<Heading>());
        Ok(if after_heading {
            Value::from("lead")
        } else {
            Value::Null
        })
    });
    let title = Callback::closure(|node| {
        let Value::String(class) = node.data().get("attributes/class")? else {
            panic!("the class is not a string");
        };
        Ok(Value::from(format!("has {}", class.to_string_lossy())))
    });
    let defaults = array([(
        PARAGRAPH,
        Value::Array(array([
            ("class", class.into_value()),
            ("title", title.into_value()),
        ])),
    )]);

    assert_eq!(
        convert_with_extensions(extensions, "# Title\n\n{.intro}\nText", defaults, &[], None),
        "<h1>Title</h1>\n<p class=\"intro lead\" title=\"has intro\">Text</p>"
    );
}

#[rstest]
#[case::attributes_first(attributes_first)]
#[case::default_attributes_first(default_attributes_first)]
fn testListenerWithLowerPriorityCanEnforceAttributes(#[case] extensions: ExtensionOrder) {
    let listener: Listener = share(|event: &mut dyn EventInterface| {
        if let Some(event) = event.downcast_mut::<DocumentParsedEvent>() {
            for node in event.get_document().iterator(0) {
                if node.is_instance_of(LINK) {
                    node.data_mut()
                        .set("attributes/rel", Value::from("nofollow"))?;
                }
            }
        }
        Ok(())
    });
    let defaults = array([(LINK, Value::Array(array([("rel", Value::from("help"))])))]);

    assert_eq!(
        convert_with_extensions(
            extensions,
            "[link](/url){rel=author}",
            defaults,
            &[],
            Some(listener)
        ),
        "<p><a rel=\"nofollow\" href=\"/url\">link</a></p>"
    );
}

#[rstest]
#[case::top("[]", "# Foo\n\n[link](/url)")]
#[case::before_headings(r#"{"position": "before-headings"}"#, "# Foo\n\n[link](/url)")]
#[case::placeholder(
    r#"{"position": "placeholder", "placeholder": "[TOC]"}"#,
    "[TOC]\n\n# Foo\n\n[link](/url)"
)]
fn testNodesAddedByOtherExtensions(#[case] table_of_contents: &str, #[case] markdown: &str) {
    let slug = Callback::closure(|node| {
        let permalink = node.downcast::<HeadingPermalink>().unwrap();
        Ok(Value::from(permalink.get_slug()))
    });
    let defaults = array([
        (
            TABLE_OF_CONTENTS,
            Value::Array(array([
                ("id", Value::from("toc")),
                ("class", Value::from("nav")),
            ])),
        ),
        (
            HEADING_PERMALINK,
            Value::Array(array([("data-slug", slug.into_value())])),
        ),
        (LINK, Value::Array(array([("target", Value::from("_top"))]))),
    ]);
    let environment = Environment::new(&array([
        ("table_of_contents", json(table_of_contents)),
        (
            "heading_permalink",
            json(r##"{"symbol": "#", "title": ""}"##),
        ),
        (
            "default_attributes",
            Value::Array(array([("attributes", Value::Array(defaults))])),
        ),
    ]))
    .unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
        .add_extension(share(DefaultAttributesExtension))
        .unwrap();
    environment
        .add_extension(share(HeadingPermalinkExtension))
        .unwrap();
    environment
        .add_extension(share(TableOfContentsExtension))
        .unwrap();

    let expected_html = r##"<ul class="table-of-contents nav" id="toc">
<li><a href="#content-foo">Foo</a></li>
</ul>
<h1><a data-slug="foo" id="content-foo" href="#content-foo" class="heading-permalink" aria-hidden="true" tabindex="-1" title="">#</a>Foo</h1>
<p><a target="_top" href="/url">link</a></p>"##;

    assert_eq!(
        convert(&MarkdownConverter::new(environment), markdown).trim_end(),
        expected_html
    );
}

#[test]
fn testNodeAddedBeforeTheDefaultsGetsThemOnlyOnce() {
    let environment = Environment::new(&array([
        ("heading_permalink", json(r#"{"insert": "none"}"#)),
        (
            "default_attributes",
            Value::Array(array([(
                "attributes",
                Value::Array(array([(
                    HEADING_PERMALINK,
                    Value::Array(array([("class", Value::from("nav"))])),
                )])),
            )])),
        ),
    ]))
    .unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
        .add_extension(share(DefaultAttributesExtension))
        .unwrap();
    environment
        .add_extension(share(HeadingPermalinkExtension))
        .unwrap();

    let permalink = HeadingPermalink::node("foo");
    let added = permalink.clone();
    environment
        .add_event_listener(
            DOCUMENT_PARSED_EVENT,
            share(move |event: &mut dyn EventInterface| {
                if let Some(event) = event.downcast_mut::<DocumentParsedEvent>() {
                    let heading = event.get_document().first_child().unwrap();
                    heading.append_child(&added)?;
                }
                Ok(())
            }),
            0,
        )
        .unwrap();

    MarkdownConverter::new(environment)
        .convert("# Foo")
        .unwrap();

    assert_eq!(
        permalink.data().get("attributes/class").unwrap(),
        Value::from("nav")
    );
}

/// Every value form, in both callable-handling modes.
#[test]
fn testValueForm() {
    attribute_callbacks::register();
    for (name, value, strict_callables, expected_class) in provide_value_forms() {
        let html = convert_link(value, strict_callables).unwrap();

        assert_eq!(
            html,
            format!(
                "<p><a class=\"{expected_class}\" href=\"https://commonmark.thephpleague.com\">league/commonmark</a></p>"
            ),
            "{name}"
        );
    }
}

/// `provideValueForms()`.
fn provide_value_forms() -> Vec<(String, Value, bool, String)> {
    let static_method = format!("{CLASS}::cssClass");
    let closure = || Callback::closure(|_node| Ok(Value::from("from-closure"))).into_value();

    let mut forms = Vec::new();

    // Strings which happen to name a PHP function are values, not callbacks (#1123)
    for collision in ["link", "header", "key", "range", "current"] {
        forms.push((
            format!("strict: \"{collision}\""),
            Value::from(collision),
            true,
            collision.to_owned(),
        ));
    }

    let mut push = |name: &str, value: Value, strict: bool, expected: &str| {
        forms.push((name.to_owned(), value, strict, expected.to_owned()));
    };

    push(
        "strict: multi-word string",
        Value::from("btn btn-link"),
        true,
        "btn btn-link",
    );
    push("strict: zero class", Value::from("0 btn"), true, "0 btn");
    push(
        "strict: string[]",
        list(&["btn", "btn-primary"]),
        true,
        "btn btn-primary",
    );
    push(
        "strict: static method string",
        Value::from(static_method.as_str()),
        true,
        &static_method,
    );
    push(
        "strict: array callable",
        list(&[CLASS, "cssClass"]),
        true,
        &format!("{CLASS} cssClass"),
    );
    push("strict: closure", closure(), true, "from-closure");
    push(
        "strict: fromCallable",
        attribute_callbacks::css_class_closure(),
        true,
        "from-static-method",
    );
    push(
        "strict: invokable object",
        attribute_callbacks::invokable(),
        true,
        "from-invokable",
    );

    push(
        "legacy: multi-word string",
        Value::from("btn btn-link"),
        false,
        "btn btn-link",
    );
    push(
        "legacy: string[]",
        list(&["btn", "btn-primary"]),
        false,
        "btn btn-primary",
    );
    push(
        "legacy: static method string",
        Value::from(static_method.as_str()),
        false,
        "from-static-method",
    );
    push(
        "legacy: array callable",
        list(&[CLASS, "cssClass"]),
        false,
        "from-static-method",
    );
    push("legacy: closure", closure(), false, "from-closure");
    push(
        "legacy: fromCallable",
        attribute_callbacks::css_class_closure(),
        false,
        "from-static-method",
    );
    push(
        "legacy: invokable object",
        attribute_callbacks::invokable(),
        false,
        "from-invokable",
    );

    forms
}

/// Legacy mode still invokes string callables, but a value which collided with an unrelated function
/// should name the configuration responsible rather than failing inside that function.
#[test]
fn testCollidingStringInLegacyModeNamesTheConfiguration() {
    // provideCollidingStrings(): wrong argument count, wrong argument type
    for value in ["link", "header"] {
        // Only the wording this library controls is asserted here; PHP's own message for the collided
        // function differs between versions, and is covered by the previous-exception test below
        let e = convert_link(Value::from(value), false).unwrap_err();
        assert_eq!(
            e.class(),
            "League\\Config\\Exception\\InvalidConfigurationException"
        );
        assert!(
            e.message().contains(&format!(
                "The \"class\" attribute configured for {LINK} is the string \"{value}\", which PHP also treats as a callable, so it was called with the node and failed:"
            )),
            "{e}"
        );
    }
}

/// The underlying error is preserved so the original cause is never lost.
#[test]
fn testCollidingStringExceptionKeepsTheOriginalError() {
    let e = convert_link(Value::from("link"), false).unwrap_err();
    assert_eq!(
        e.class(),
        "League\\Config\\Exception\\InvalidConfigurationException"
    );

    let previous = e.get_previous().unwrap();

    assert_eq!(previous.class(), "ArgumentCountError");
    assert!(e.message().contains(previous.message()), "{e}");
}

/// Only values which actually get invoked can fail, so a collision configured for a node type the
/// document never contains stays inert.
#[test]
fn testCollidingStringIsInertWhenNoSuchNodeExists() {
    let config = array([(
        "default_attributes",
        Value::Array(array([(
            TABLE,
            Value::Array(array([("class", Value::from("link"))])),
        )])),
    )]);

    assert_eq!(
        converted(&config, true, "no tables here").unwrap(),
        "<p>no tables here</p>"
    );
}

/// Strict mode makes no exception for arrays which happen to be callable, so enabling it produces
/// exactly the behavior 3.0 will have.
#[test]
fn testEveryArrayIsLiteralInStrictMode() {
    attribute_callbacks::register();
    assert_eq!(
        convert_link(list(&[CLASS, "cssClass"]), true).unwrap(),
        format!(
            "<p><a class=\"{CLASS} cssClass\" href=\"https://commonmark.thephpleague.com\">league/commonmark</a></p>"
        )
    );
}

#[test]
fn testBooleanValue() {
    // provideBothModes(): strict, legacy
    for strict_callables in [true, false] {
        let config = array([(
            "default_attributes",
            Value::Array(array([
                (
                    "attributes",
                    Value::Array(array([(
                        LINK,
                        Value::Array(array([("data-tracked", Value::Bool(true))])),
                    )])),
                ),
                ("strict_callables", Value::Bool(strict_callables)),
            ])),
        )]);

        assert_eq!(
            converted(&config, false, LINK_MARKDOWN).unwrap(),
            "<p><a data-tracked href=\"https://commonmark.thephpleague.com\">league/commonmark</a></p>",
            "{strict_callables}"
        );
    }
}

/// The upgrade path for someone already using the flat shape: keep it, add the toggle.
#[test]
fn testFlatShapeWithToggleAppliesStrictHandling() {
    let config = array([(
        "default_attributes",
        Value::Array(array([
            (LINK, Value::Array(array([("class", Value::from("link"))]))),
            ("strict_callables", Value::Bool(true)),
        ])),
    )]);

    assert_eq!(
        converted(&config, false, LINK_MARKDOWN).unwrap(),
        "<p><a class=\"link\" href=\"https://commonmark.thephpleague.com\">league/commonmark</a></p>"
    );
}

/// A callback typed against an interface the configured node implements is still a valid callback.
#[test]
fn testLegacyCallbackTypedAgainstAnImplementedInterfaceIsAccepted() {
    attribute_callbacks::register();
    let config = array([(
        "default_attributes",
        Value::Array(array([(
            FENCED_CODE,
            Value::Array(array([(
                "class",
                Value::from(format!("{CLASS}::stringContainerClass")),
            )])),
        )])),
    )]);

    assert_eq!(
        converted(&config, false, "```\nhi\n```").unwrap(),
        "<pre><code class=\"from-interface-typed\">hi\n</code></pre>"
    );
}

/// `convertLink($value, $strictCallables)`.
fn convert_link(value: Value, strict_callables: bool) -> Result<String> {
    let config = array([(
        "default_attributes",
        Value::Array(array([
            (
                "attributes",
                Value::Array(array([(LINK, Value::Array(array([("class", value)])))])),
            ),
            ("strict_callables", Value::Bool(strict_callables)),
        ])),
    )]);

    converted(&config, false, LINK_MARKDOWN)
}

/// `provideTestCases()`.
fn provide_test_cases() -> Vec<(String, PhpArray, String)> {
    let markdown = "# Hello World

Welcome to my blog!

## About Me

I'm a nerd who **loves** the [league/commonmark](https://commonmark.thephpleague.com) library.";

    let plain = "<h1>Hello World</h1>
<p>Welcome to my blog!</p>
<h2>About Me</h2>
<p>I'm a nerd who <strong>loves</strong> the <a href=\"https://commonmark.thephpleague.com\">league/commonmark</a> library.</p>";

    let heading_class = Callback::closure(|node| {
        let level = node.downcast::<Heading>().map(|heading| heading.level);
        if level == Some(1) {
            return Ok(Value::from("page-title"));
        }

        Ok(Value::Null)
    })
    .into_value();

    vec![
        (markdown.to_owned(), PhpArray::new(), plain.to_owned()),
        (
            markdown.to_owned(),
            array([("default_attributes", Value::Array(PhpArray::new()))]),
            plain.to_owned(),
        ),
        (
            markdown.to_owned(),
            array([(
                "default_attributes",
                Value::Array(array([
                    (
                        PARAGRAPH,
                        Value::Array(array([(
                            "class",
                            list(&["text-center", "font-comic-sans"]),
                        )])),
                    ),
                    (
                        LINK,
                        Value::Array(array([
                            ("class", Value::from("btn btn-link")),
                            ("target", Value::from("_blank")),
                        ])),
                    ),
                    (
                        HEADING,
                        Value::Array(array([("class", heading_class)])),
                    ),
                ])),
            )]),
            "<h1 class=\"page-title\">Hello World</h1>
<p class=\"text-center font-comic-sans\">Welcome to my blog!</p>
<h2>About Me</h2>
<p class=\"text-center font-comic-sans\">I'm a nerd who <strong>loves</strong> the <a class=\"btn btn-link\" target=\"_blank\" href=\"https://commonmark.thephpleague.com\" rel=\"noopener noreferrer\">league/commonmark</a> library.</p>"
                .to_owned(),
        ),
        bootstrap_test_case(),
    ]
}

/// One last test to theme some Bootstrap 4 content (`provideTestCases()`).
fn bootstrap_test_case() -> (String, PhpArray, String) {
    let lead_class = Callback::closure(|paragraph| {
        let previous_level = paragraph
            .previous()
            .and_then(|previous| previous.downcast::<Heading>().map(|heading| heading.level));
        if previous_level == Some(1) {
            return Ok(Value::from("lead"));
        }

        Ok(Value::Null)
    })
    .into_value();

    (
        "# U.S. National Parks

The United States has some amazing national parks.

As William Shakespeare once said:

> One touch of nature makes the whole world kin.

## My Favorites

| Park        | Location                | Established       |
| ----------- | ----------------------- | ----------------- |
| Yellowstone | Montana, Wyoming, Idaho | March 1, 1872     |
| Yosemite    | California              | March 1, 1872     |
| Zion        | Utah                    | November 19, 1919 |"
            .to_owned(),
        array([(
            "default_attributes",
            Value::Array(array([
                (
                    TABLE,
                    Value::Array(array([("class", list(&["table", "table-responsive"]))])),
                ),
                (
                    BLOCK_QUOTE,
                    Value::Array(array([("class", Value::from("blockquote"))])),
                ),
                (PARAGRAPH, Value::Array(array([("class", lead_class)]))),
            ])),
        )]),
        "<h1>U.S. National Parks</h1>
<p class=\"lead\">The United States has some amazing national parks.</p>
<p>As William Shakespeare once said:</p>
<blockquote class=\"blockquote\">
<p>One touch of nature makes the whole world kin.</p>
</blockquote>
<h2>My Favorites</h2>
<table class=\"table table-responsive\">
<thead>
<tr>
<th>Park</th>
<th>Location</th>
<th>Established</th>
</tr>
</thead>
<tbody>
<tr>
<td>Yellowstone</td>
<td>Montana, Wyoming, Idaho</td>
<td>March 1, 1872</td>
</tr>
<tr>
<td>Yosemite</td>
<td>California</td>
<td>March 1, 1872</td>
</tr>
<tr>
<td>Zion</td>
<td>Utah</td>
<td>November 19, 1919</td>
</tr>
</tbody>
</table>"
            .to_owned(),
    )
}
