//! Upstream: league/commonmark tests/unit/Extension/DescriptionList/Node/DescriptionTest.php

use php2rs_league_commonmark::extension::description_list::Description;

#[test]
fn testTightnessConstructorGetterAndSetter() {
    let mut description = Description::default();
    assert!(!description.is_tight());

    description.set_tight(true);
    assert!(description.is_tight());

    description.set_tight(false);
    assert!(!description.is_tight());

    let description = Description::new(true);
    assert!(description.is_tight());
}
