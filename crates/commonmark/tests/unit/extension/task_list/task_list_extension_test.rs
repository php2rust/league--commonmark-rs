//! Upstream: league/commonmark tests/unit/Extension/TaskList/TaskListExtensionTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::Environment;
use php2rs_league_commonmark::extension::attributes::AttributesExtension;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::footnote::FootnoteExtension;
use php2rs_league_commonmark::extension::task_list::TaskListExtension;
use php2rs_league_commonmark::share;

use crate::support::convert;

#[test]
fn testTaskLists() {
    let input = r"- [x] foo
  - [ ] bar
  - [X] baz
- [ ] bim

* [x] foo
* [X] bar
* [ ] baz

This works for ordered lists too:

1. [x] foo
2. [X] bar
3. [ ] baz

Some examples which should not match:

 - Checkbox [x] in the middle
 - Checkbox at the end [ ]
 - [  ] too many spaces
 - [x]no space after the marker
 - **[x] Checkbox inside of emphasis**
 - No text, as shown in these examples:
   - [x]
   - [ ]
   -    [x]
   -           [x]

Here's a test using `<del>`:

 - [x] <del>Checkbox inside of strikeout</del>

And another which does not render the checkbox:

 - <del>[x] Checkbox inside of strikeout</del>
";

    let expected = r#"<ul>
<li><input checked="" disabled="" type="checkbox"> foo
<ul>
<li><input disabled="" type="checkbox"> bar</li>
<li><input checked="" disabled="" type="checkbox"> baz</li>
</ul>
</li>
<li><input disabled="" type="checkbox"> bim</li>
</ul>
<ul>
<li><input checked="" disabled="" type="checkbox"> foo</li>
<li><input checked="" disabled="" type="checkbox"> bar</li>
<li><input disabled="" type="checkbox"> baz</li>
</ul>
<p>This works for ordered lists too:</p>
<ol>
<li><input checked="" disabled="" type="checkbox"> foo</li>
<li><input checked="" disabled="" type="checkbox"> bar</li>
<li><input disabled="" type="checkbox"> baz</li>
</ol>
<p>Some examples which should not match:</p>
<ul>
<li>Checkbox [x] in the middle</li>
<li>Checkbox at the end [ ]</li>
<li>[  ] too many spaces</li>
<li>[x]no space after the marker</li>
<li><strong>[x] Checkbox inside of emphasis</strong></li>
<li>No text, as shown in these examples:
<ul>
<li>[x]</li>
<li>[ ]</li>
<li>[x]</li>
<li>
<pre><code>      [x]
</code></pre>
</li>
</ul>
</li>
</ul>
<p>Here's a test using <code>&lt;del&gt;</code>:</p>
<ul>
<li><input checked="" disabled="" type="checkbox"> <del>Checkbox inside of strikeout</del></li>
</ul>
<p>And another which does not render the checkbox:</p>
<ul>
<li><del>[x] Checkbox inside of strikeout</del></li>
</ul>
"#;

    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment.add_extension(share(TaskListExtension)).unwrap();

    let converter = MarkdownConverter::new(environment);

    assert_eq!(convert(&converter, input), expected);
}

#[test]
fn testWhitespaceInsideTaskMarkers() {
    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment.add_extension(share(TaskListExtension)).unwrap();
    let converter = MarkdownConverter::new(environment);

    for space in ['\t', '\u{b}', '\u{c}'] {
        assert_eq!(
            convert(&converter, &format!("- [{space}] todo")),
            "<ul>\n<li><input disabled=\"\" type=\"checkbox\"> todo</li>\n</ul>\n",
            "{space:?}"
        );
    }

    assert_eq!(
        convert(
            &converter,
            "- [\t ] todo\n- [\t]todo\n- []  todo\n- [\u{a0}] todo"
        ),
        "<ul>\n<li>[\t ] todo</li>\n<li>[\t]todo</li>\n<li>[]  todo</li>\n<li>[\u{a0}] todo</li>\n</ul>\n"
    );
}

#[test]
fn testTaskMarkersAfterAttributesAndFootnoteDefinitions() {
    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment.add_extension(share(TaskListExtension)).unwrap();
    environment
        .add_extension(share(AttributesExtension))
        .unwrap();
    environment.add_extension(share(FootnoteExtension)).unwrap();

    let converter = MarkdownConverter::new(environment);

    let html = convert(&converter, "- {.done}\n  [x] Ship it");
    assert!(
        html.contains(
            r#"<li class="done"><input checked="" disabled="" type="checkbox"> Ship it</li>"#
        ),
        "{html}"
    );
    let html = convert(&converter, "- [^1]: note\n\n  [x] bar\n\n[^1]");
    assert!(
        html.contains(r#"<p><input checked="" disabled="" type="checkbox"> bar</p>"#),
        "{html}"
    );
}
