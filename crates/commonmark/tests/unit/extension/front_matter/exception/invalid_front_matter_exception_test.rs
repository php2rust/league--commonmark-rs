//! Upstream: league/commonmark tests/unit/Extension/FrontMatter/Exception/InvalidFrontMatterExceptionTest.php

use php2rs_league_commonmark::exception::Error;
use php2rs_league_commonmark::extension::front_matter::exception::wrap;

#[test]
fn testWrap() {
    let previous = Error::Php {
        class: "RuntimeException",
        message: "Something bad happened".to_owned(),
    };

    let ex = wrap(previous.clone());

    assert_eq!(
        ex.message(),
        "Failed to parse front matter: Something bad happened"
    );
    assert_eq!(ex.get_previous(), Some(&previous));
}
