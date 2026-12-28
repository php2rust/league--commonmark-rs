//! Upstream: league/commonmark tests/unit/Delimiter/DelimiterParserTest.php

use std::cell::Cell;

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::delimiter::Delimiter;
use php2rs_league_commonmark::delimiter::processor::DelimiterProcessorInterface;
use php2rs_league_commonmark::environment::{Aware, Environment};
use php2rs_league_commonmark::exception::Result;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::share;

use crate::support::convert as render;

/// A processor that never matches, so its delimiters stay in the output.
#[derive(Debug, Clone, Copy)]
struct Processor {
    character: &'static str,
    min_length: i64,
    is_transparent: bool,
}

/// `createProcessor()`.
const fn processor(character: &'static str, min_length: i64) -> Processor {
    Processor {
        character,
        min_length,
        is_transparent: false,
    }
}

/// `createTransparentProcessor()`.
const fn transparent(character: &'static str, min_length: i64) -> Processor {
    Processor {
        character,
        min_length,
        is_transparent: true,
    }
}

impl Aware for Processor {}

impl DelimiterProcessorInterface for Processor {
    fn get_opening_character(&self) -> String {
        self.character.to_owned()
    }

    fn get_closing_character(&self) -> String {
        self.character.to_owned()
    }

    fn get_min_length(&self) -> i64 {
        self.min_length
    }

    fn get_delimiter_use(&self, _opener: &Delimiter, _closer: &Delimiter) -> Result<i64> {
        Ok(0)
    }

    fn process(&self, _opener: &Node, _closer: &Node, _delimiter_use: i64) -> Result<()> {
        Ok(())
    }

    fn is_transparent(&self) -> bool {
        self.is_transparent
    }
}

fn convert(markdown: &str, processors: &[Processor]) -> String {
    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    for processor in processors {
        environment
            .add_delimiter_processor(share(*processor))
            .unwrap();
    }

    render(&MarkdownConverter::new(environment), markdown)
        .trim_end()
        .to_owned()
}

#[test]
fn testLooksPastTransparentDelimiters() {
    let processors = [transparent("=", 1)];

    assert_eq!(
        "<p>a<strong>==b==</strong>c</p>",
        convert("a**==b==**c", &processors)
    );
    assert_eq!("<p>a<em>=b=</em>c</p>", convert("a*=b=*c", &processors));
}

#[test]
fn testStopsAtOtherDelimiters() {
    assert_eq!(
        "<p>a**==b==**c</p>",
        convert("a**==b==**c", &[processor("=", 1)])
    );
    assert_eq!("<p>a**==b==**c</p>", convert("a**==b==**c", &[]));
}

#[test]
fn testLooksPastSeveralTransparentRuns() {
    let processors = [transparent("=", 1), transparent("+", 1)];

    assert_eq!(
        "<p>a<strong>=++b++=</strong>c</p>",
        convert("a**=++b++=**c", &processors)
    );
    assert_eq!(
        "<p>a**=++(b)++=**c</p>",
        convert("a**=++(b)++=**c", &processors)
    );
    assert_eq!(
        "<p>a**=++b++=**c</p>",
        convert("a**=++b++=**c", &[processors[0], processor("+", 1)])
    );
}

#[test]
fn testRunShorterThanMinimumLengthIsNotTransparent() {
    let processors = [transparent("=", 2)];

    assert_eq!("<p>a**=b=**c</p>", convert("a**=b=**c", &processors));
    assert_eq!(
        "<p>a<strong>==b==</strong>c</p>",
        convert("a**==b==**c", &processors)
    );
}

#[test]
fn testRunLengthDecidesWhichProcessorIsAsked() {
    let processors = [processor("=", 1), transparent("=", 2)];

    assert_eq!("<p>a**=b=**c</p>", convert("a**=b=**c", &processors));
    assert_eq!(
        "<p>a<strong>==b==</strong>c</p>",
        convert("a**==b==**c", &processors)
    );

    let processors = [transparent("=", 2), processor("=", 3)];

    assert_eq!("<p>a**=b=**c</p>", convert("a**=b=**c", &processors));
    assert_eq!(
        "<p>a<strong>==b==</strong>c</p>",
        convert("a**==b==**c", &processors)
    );
    assert_eq!(
        "<p>a**===b===**c</p>",
        convert("a**===b===**c", &processors)
    );
}

/// A transparent processor whose length may only be read after it was added.
#[derive(Debug, Default)]
struct LateProcessor {
    is_registered: Cell<bool>,
}

impl Aware for LateProcessor {}

impl DelimiterProcessorInterface for LateProcessor {
    fn get_opening_character(&self) -> String {
        "=".to_owned()
    }

    fn get_closing_character(&self) -> String {
        "=".to_owned()
    }

    fn get_min_length(&self) -> i64 {
        assert!(
            self.is_registered.get(),
            "The configuration is only injected after the processor is added"
        );
        1
    }

    fn get_delimiter_use(&self, _opener: &Delimiter, _closer: &Delimiter) -> Result<i64> {
        Ok(0)
    }

    fn process(&self, _opener: &Node, _closer: &Node, _delimiter_use: i64) -> Result<()> {
        Ok(())
    }

    fn is_transparent(&self) -> bool {
        true
    }
}

#[test]
fn testMinimumLengthIsNotNeededBeforeTheConfigurationIsAvailable() {
    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    let processor = share(LateProcessor::default());
    environment
        .add_delimiter_processor(processor.clone())
        .unwrap();
    processor.is_registered.set(true);

    let html = render(&MarkdownConverter::new(environment), "a*=b*c");
    assert_eq!("<p>a<em>=b</em>c</p>", html.trim_end());
}
