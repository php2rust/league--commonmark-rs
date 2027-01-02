//! Upstream: league/commonmark tests/unit/Extension/SmartPunct/QuoteProcessorTest.php

use php2rs_league_commonmark::delimiter::Delimiter;
use php2rs_league_commonmark::delimiter::processor::DelimiterProcessorInterface;
use php2rs_league_commonmark::extension::smart_punct::{
    DOUBLE_QUOTE_CLOSER, DOUBLE_QUOTE_OPENER, Quote, QuoteProcessor, SINGLE_QUOTE_CLOSER,
    SINGLE_QUOTE_OPENER,
};
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::node::block::Paragraph;
use php2rs_league_commonmark::node::inline::Text;

/// `$this->createMock(DelimiterInterface::class)`: any delimiter.
fn mock_delimiter() -> Delimiter {
    Delimiter::new("'", 1, Text::node(""), false, false, None)
}

/// A node holds the one before it weakly, so the quote inserted before
/// `closer` needs a parent to stay alive, which PHP's detached nodes don't.
fn owner(opener: &Node, closer: &Node) -> Node {
    let owner = Node::new(Paragraph::default());
    owner.append_child(opener).unwrap();
    owner.append_child(closer).unwrap();
    owner
}

#[test]
fn testSingleQuoteProcessor() {
    let mock_delimiter = mock_delimiter();

    let processor =
        QuoteProcessor::create_single_quote_processor(SINGLE_QUOTE_OPENER, SINGLE_QUOTE_CLOSER);
    assert_eq!(processor.get_opening_character(), "'");
    assert_eq!(processor.get_closing_character(), "'");
    assert_eq!(processor.get_min_length(), 1);
    assert_eq!(
        processor
            .get_delimiter_use(&mock_delimiter, &mock_delimiter)
            .unwrap(),
        1
    );

    let opener = Text::node("");
    let closer = Text::node("");
    let _owner = owner(&opener, &closer);
    processor.process(&opener, &closer, 1).unwrap();
    assert_eq!(opener.next().unwrap().literal().as_deref(), Some("‘"));
    assert_eq!(closer.previous().unwrap().literal().as_deref(), Some("’"));
}

#[test]
fn testDoubleQuoteProcessor() {
    let mock_delimiter = mock_delimiter();

    let processor =
        QuoteProcessor::create_double_quote_processor(DOUBLE_QUOTE_OPENER, DOUBLE_QUOTE_CLOSER);
    assert_eq!(processor.get_opening_character(), "\"");
    assert_eq!(processor.get_closing_character(), "\"");
    assert_eq!(processor.get_min_length(), 1);
    assert_eq!(
        processor
            .get_delimiter_use(&mock_delimiter, &mock_delimiter)
            .unwrap(),
        1
    );

    let opener = Text::node("");
    let closer = Text::node("");
    let _owner = owner(&opener, &closer);
    processor.process(&opener, &closer, 1).unwrap();
    assert!(opener.next().unwrap().is::<Quote>());
    assert!(closer.previous().unwrap().is::<Quote>());
    assert_eq!(opener.next().unwrap().literal().as_deref(), Some("“"));
    assert_eq!(closer.previous().unwrap().literal().as_deref(), Some("”"));
}
