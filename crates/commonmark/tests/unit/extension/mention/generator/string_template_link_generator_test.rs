//! Upstream: league/commonmark tests/unit/Extension/Mention/Generator/StringTemplateLinkGeneratorTest.php

use php2rs_league_commonmark::extension::mention::Mention;
use php2rs_league_commonmark::extension::mention::generator::{
    MentionGeneratorInterface, StringTemplateLinkGenerator,
};
use php2rs_league_commonmark::node::inline::Text;

#[test]
fn testIt() {
    let generator = StringTemplateLinkGenerator::new("https://www.twitter.com/%s");

    let mention = generator
        .generate_mention(&Mention::node("test", "@", "colinodell", None).unwrap())
        .unwrap()
        .unwrap();
    assert!(mention.is::<Mention>());

    assert_eq!(
        mention.downcast::<Mention>().unwrap().get_url(),
        "https://www.twitter.com/colinodell"
    );

    let label = mention.first_child().unwrap();
    assert!(label.is::<Text>());
    assert_eq!(label.literal().as_deref(), Some("@colinodell"));
}
