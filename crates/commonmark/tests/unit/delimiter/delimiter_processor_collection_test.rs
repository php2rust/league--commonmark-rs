//! Upstream: league/commonmark tests/unit/Delimiter/DelimiterProcessorCollectionTest.php

use php2rs_league_commonmark::delimiter::processor::SharedDelimiterProcessor;
use php2rs_league_commonmark::delimiter::{
    Delimiter, DelimiterProcessorCollection, DelimiterProcessorInterface,
};
use php2rs_league_commonmark::environment::Aware;
use php2rs_league_commonmark::exception::Result;
use php2rs_league_commonmark::node::Node;

use crate::support::assert_error;

/// Upstream's stub: the given characters; every other method returns its
/// type's default.
#[derive(Debug)]
struct StubProcessor {
    opening: &'static str,
    closing: &'static str,
}

impl Aware for StubProcessor {}

impl DelimiterProcessorInterface for StubProcessor {
    fn get_opening_character(&self) -> String {
        self.opening.to_owned()
    }

    fn get_closing_character(&self) -> String {
        self.closing.to_owned()
    }

    fn get_min_length(&self) -> i64 {
        0
    }

    fn get_delimiter_use(&self, _opener: &Delimiter, _closer: &Delimiter) -> Result<i64> {
        Ok(0)
    }

    fn process(&self, _opener: &Node, _closer: &Node, _delimiter_use: i64) -> Result<()> {
        Ok(())
    }
}

fn stub(opening: &'static str, closing: &'static str) -> SharedDelimiterProcessor {
    php2rs_league_commonmark::share(StubProcessor { opening, closing })
}

#[test]
fn testAddNewProcessor() {
    let mut collection = DelimiterProcessorCollection::new();
    let processor1 = stub("*", "*");
    collection.add(processor1.clone()).unwrap();
    let processor2 = stub("_", "_");
    collection.add(processor2.clone()).unwrap();

    assert!(SharedDelimiterProcessor::ptr_eq(
        &processor1,
        &collection.get_delimiter_processor("*").unwrap()
    ));
    assert!(SharedDelimiterProcessor::ptr_eq(
        &processor2,
        &collection.get_delimiter_processor("_").unwrap()
    ));
}

/// The stubs' closing character is `''`, as PHPUnit's stub returns.
#[test]
fn testAddProcessorForCharacterAlreadyRegistered() {
    let mut collection = DelimiterProcessorCollection::new();
    collection.add(stub("*", "")).unwrap();
    assert_error(
        collection.add(stub("*", "")),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "Delim processor for character \"*\" already exists",
    );
}
