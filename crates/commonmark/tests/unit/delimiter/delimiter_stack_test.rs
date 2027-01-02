//! Upstream: league/commonmark tests/unit/Delimiter/DelimiterStackTest.php
//!
//! The stack owns its delimiters: a delimiter is named by its place in the
//! stack (the order of `push()`, from 0), and `getPrevious()`/`getNext()`
//! give those places.

use php2rs_league_commonmark::delimiter::{Delimiter, DelimiterId, DelimiterStack, StackBottom};
use php2rs_league_commonmark::node::inline::Text;

#[expect(
    clippy::fn_params_excessive_bools,
    reason = "the parameters of PHP's Delimiter constructor"
)]
fn delim(char: &str, can_open: bool, can_close: bool, index: Option<i64>) -> Delimiter {
    Delimiter::new(char, 1, Text::node(char), can_open, can_close, index)
}

/// `[getPrevious(), getNext()]` of each delimiter.
fn links(
    stack: &DelimiterStack,
    ids: &[DelimiterId],
) -> Vec<(Option<DelimiterId>, Option<DelimiterId>)> {
    ids.iter()
        .map(|&id| {
            let d = stack.delimiter(id);
            (d.get_previous(), d.get_next())
        })
        .collect()
}

/// The three delimiters most tests push: `*` (opener), `_`, `*` (closer).
fn stack_of_three() -> DelimiterStack {
    let mut stack = DelimiterStack::default();
    stack.push(delim("*", true, false, None));
    stack.push(delim("_", false, false, None));
    stack.push(delim("*", false, true, None));
    stack
}

#[test]
fn testPush() {
    let delim1 = delim("*", true, false, None);
    let delim2 = delim("_", false, false, None);
    let delim3 = delim("*", false, true, None);
    assert_eq!(
        [&delim1, &delim2, &delim3].map(|d| (d.get_previous(), d.get_next())),
        [(None, None); 3]
    );

    let mut stack = DelimiterStack::default();
    assert_eq!(stack.search_by_character(&["*"]), None);
    assert_eq!(stack.search_by_character(&["_"]), None);

    stack.push(delim1);
    assert_eq!(stack.search_by_character(&["*"]), Some(0));
    assert_eq!(stack.search_by_character(&["_"]), None);
    assert_eq!(links(&stack, &[0]), [(None, None)]);

    stack.push(delim2);
    assert_eq!(stack.search_by_character(&["*"]), Some(0));
    assert_eq!(stack.search_by_character(&["_"]), Some(1));
    assert_eq!(links(&stack, &[0, 1]), [(None, Some(1)), (Some(0), None)]);

    stack.push(delim3);
    assert_eq!(stack.search_by_character(&["*"]), Some(2));
    assert_eq!(stack.search_by_character(&["_"]), Some(1));
    assert_eq!(
        links(&stack, &[0, 1, 2]),
        [(None, Some(1)), (Some(0), Some(2)), (Some(1), None)]
    );
}

#[test]
fn testRemoveDelimiter() {
    let mut stack = stack_of_three();
    assert_eq!(
        links(&stack, &[0, 1, 2]),
        [(None, Some(1)), (Some(0), Some(2)), (Some(1), None)]
    );

    stack.remove_delimiter(1);
    assert_eq!(
        links(&stack, &[0, 1, 2]),
        [(None, Some(2)), (None, None), (Some(0), None)]
    );

    stack.remove_delimiter(2);
    assert_eq!(links(&stack, &[0, 2]), [(None, None), (None, None)]);
}

#[test]
fn testRemoveDelimitersBetween() {
    let mut stack = DelimiterStack::default();
    for (i, c) in ["*", "_", "*", "_", "*"].iter().enumerate() {
        stack.push(delim(c, false, false, Some(i64::try_from(i).unwrap())));
    }

    stack.remove_delimiters_between(0, 4);

    assert_eq!(
        links(&stack, &[0, 1, 2, 3, 4]),
        [
            (None, Some(4)),
            (None, None),
            (None, None),
            (None, None),
            (Some(0), None)
        ]
    );
}

#[test]
fn testFindEarliest() {
    let mut stack = DelimiterStack::default();
    stack.push(delim("*", true, false, Some(0)));
    stack.push(delim("_", false, false, Some(17)));
    stack.push(delim("*", false, true, Some(24)));

    let index = |stack: &DelimiterStack, id| stack.delimiter(id).get_index().unwrap();
    let (i1, i2, i3) = (index(&stack, 0), index(&stack, 1), index(&stack, 2));
    assert_eq!(
        [
            stack.find_earliest(-1),
            stack.find_earliest(i1),
            stack.find_earliest(i2),
            stack.find_earliest(i3)
        ],
        [Some(0), Some(1), Some(2), None]
    );
}

#[test]
fn testRemoveAll() {
    let mut stack = stack_of_three();
    stack.remove_all(StackBottom::Delimiter(None));

    assert_eq!(links(&stack, &[0, 1, 2]), [(None, None); 3]);
    assert_eq!(stack.search_by_character(&["*"]), None);
    assert_eq!(stack.search_by_character(&["_"]), None);
}

#[test]
fn testRemoveAllWithStackBottomGiven() {
    let mut stack = stack_of_three();
    stack.remove_all(StackBottom::Delimiter(Some(1)));

    assert_eq!(stack.search_by_character(&["*"]), Some(0));
    assert_eq!(stack.search_by_character(&["_"]), Some(1));
    assert_eq!(
        links(&stack, &[0, 1, 2]),
        [(None, Some(1)), (Some(0), None), (None, None)]
    );
}

#[test]
fn testRemoveEarlierMatches() {
    let mut stack = stack_of_three();
    let active = |stack: &DelimiterStack| [0, 1, 2].map(|id| stack.delimiter(id).is_active());
    assert_eq!(active(&stack), [true, true, true]);

    stack.remove_earlier_matches("*");
    assert_eq!(active(&stack), [false, true, false]);

    stack.remove_earlier_matches("_");
    assert!(!stack.delimiter(1).is_active());
}

#[test]
fn testAddBracket() {
    let text1 = Text::node("[");
    let text3 = Text::node("]");
    let mut stack = DelimiterStack::default();

    stack.add_bracket(text1.clone(), 0, false);
    let first = stack.get_last_bracket().unwrap();
    assert!(first.get_node().ptr_eq(&text1));
    assert_eq!(first.get_position(), 0);
    assert!(!first.is_image());
    assert_eq!(first.get_previous(), None);
    assert!(!first.has_next());

    stack.push(delim("*", true, false, None));
    stack.add_bracket(text3.clone(), 2, true);
    let last = stack.get_last_bracket().unwrap();
    assert!(last.get_node().ptr_eq(&text3));
    assert_eq!(last.get_position(), 2);
    assert!(last.is_image());
    assert_eq!(last.get_previous(), Some(0));
    assert!(!last.has_next());
    assert!(stack.bracket(0).has_next());
}

#[test]
fn testRemoveBracket() {
    let text1 = Text::node("[");
    let text2 = Text::node("]");
    let mut stack = DelimiterStack::default();

    stack.add_bracket(text1.clone(), 0, false);
    stack.add_bracket(text2.clone(), 1, false);
    assert!(stack.get_last_bracket().unwrap().get_node().ptr_eq(&text2));
    assert!(stack.bracket(0).has_next());

    stack.remove_bracket();
    assert!(stack.get_last_bracket().unwrap().get_node().ptr_eq(&text1));
    assert!(!stack.bracket(0).has_next());
}

#[test]
fn testDeactivateLinkOpeners() {
    let mut stack = DelimiterStack::default();
    stack.add_bracket(Text::node("["), 0, false);
    assert!(stack.bracket(0).is_active());
    stack.add_bracket(Text::node("["), 1, true);
    assert!(stack.bracket(1).is_active());
    let text3 = Text::node("[");
    stack.add_bracket(text3.clone(), 2, false);
    assert!(stack.bracket(2).is_active());

    stack.deactivate_link_openers();

    assert!(stack.get_last_bracket().unwrap().get_node().ptr_eq(&text3));
    assert_eq!(
        [0, 1, 2].map(|id| stack.bracket(id).is_active()),
        [false, false, false]
    );
}

#[test]
fn testGetIndex() {
    let mut stack = DelimiterStack::default();
    stack.push(delim("*", true, false, None));
    stack.push(delim("_", true, false, Some(10)));
    stack.push(delim("*", true, true, Some(20)));
    stack.push(delim("_", false, true, None));
    stack.push(delim("*", false, true, None));

    assert_eq!(
        [0, 1, 2, 3, 4].map(|id| stack.get_index(Some(id))),
        [0, 10, 20, 21, 22]
    );
}

#[test]
fn testGetIndexWithBrackets() {
    let mut stack = DelimiterStack::default();

    stack.add_bracket(Text::node("["), 5, false);
    stack.push(delim("*", true, false, None));
    stack.push(delim("*", false, true, None));
    stack.add_bracket(Text::node("["), 20, false);
    stack.push(delim("*", true, false, None));
    stack.remove_bracket();
    stack.push(delim("*", false, true, None));

    assert_eq!(
        [0, 1, 2, 3].map(|id| stack.get_index(Some(id))),
        [6, 7, 21, 22]
    );
}

/// Upstream also asks for the index before the delimiter is pushed; here a
/// delimiter has no id before that.
#[test]
fn testGetIndexWhenNotOnTheStack() {
    let mut stack = DelimiterStack::default();
    stack.add_bracket(Text::node("["), 5, false);

    stack.push(delim("*", true, false, None));
    assert_eq!(stack.get_index(Some(0)), 6);

    stack.remove_delimiter(0);
    assert_eq!(stack.get_index(Some(0)), 0);
}

#[test]
fn testGetIndexWithMatchPosition() {
    let mut stack = DelimiterStack::default();

    stack.set_match_position(5);
    stack.push(delim("*", true, false, None));
    stack.push(delim("*", true, false, None));
    stack.set_match_position(9);
    stack.push(delim("*", false, true, None));

    assert_eq!([0, 1, 2].map(|id| stack.get_index(Some(id))), [6, 7, 10]);
}
