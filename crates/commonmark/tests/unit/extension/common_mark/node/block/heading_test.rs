//! Upstream: league/commonmark tests/unit/Extension/CommonMark/Node/Block/HeadingTest.php

use php2rs_league_commonmark::extension::common_mark::node::block::Heading;

#[test]
fn testConstructorAndGetLevel() {
    let heading = Heading::node(3);

    assert_eq!(heading.downcast::<Heading>().unwrap().level, 3);
}
