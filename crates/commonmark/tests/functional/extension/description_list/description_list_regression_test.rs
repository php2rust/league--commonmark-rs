//! Upstream: league/commonmark tests/functional/Extension/DescriptionList/DescriptionListRegressionTest.php

use commonmark::converter::MarkdownConverter;
use commonmark::environment::Environment;
use commonmark::extension::common_mark::CommonMarkCoreExtension;
use commonmark::extension::description_list::DescriptionListExtension;
use commonmark::share;
use php_value::PhpArray;

use crate::support::convert;

/// A converter with the CommonMark core and description list extensions.
pub fn converter() -> MarkdownConverter {
    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
        .add_extension(share(DescriptionListExtension))
        .unwrap();

    MarkdownConverter::new(environment)
}

/// See <https://github.com/thephpleague/commonmark/issues/692>
#[test]
fn testIssue692Regression() {
    let converter = converter();

    let input = "[Lorem ipsum dolor sit amet][foo], consectetur adipiscing elit. Cras vitae
fringilla nulla. Etiam ac lectus scelerisque justo laoreet cursus. Mauris ut
dictum urna. Integer sit amet nibh aliquam, aliquet orci ut, condimentum diam.
Vestibulum varius purus at pulvinar feugiat. Donec facilisis mauris non sapien
ullamcorper semper. Nunc quis sapien eu metus tempor elementum a at mi. Fusce
at nisi et lectus lobortis rutrum.

[foo]: https://example.com";

    let expected = "<p><a href=\"https://example.com\">Lorem ipsum dolor sit amet</a>, consectetur adipiscing elit. Cras vitae
fringilla nulla. Etiam ac lectus scelerisque justo laoreet cursus. Mauris ut
dictum urna. Integer sit amet nibh aliquam, aliquet orci ut, condimentum diam.
Vestibulum varius purus at pulvinar feugiat. Donec facilisis mauris non sapien
ullamcorper semper. Nunc quis sapien eu metus tempor elementum a at mi. Fusce
at nisi et lectus lobortis rutrum.</p>
";

    assert_eq!(convert(&converter, input), expected);
}

#[test]
fn testDescriptionWithBlankLineBetweenBlocksIsLoose() {
    let converter = converter();

    let input = "Term
:   First paragraph.

    Second paragraph.
:   Another description.";

    let expected = "<dl>
<dt>Term</dt>
<dd><p>First paragraph.</p>
<p>Second paragraph.</p></dd>
<dd>Another description.</dd>
</dl>
";

    assert_eq!(convert(&converter, input), expected);
}
