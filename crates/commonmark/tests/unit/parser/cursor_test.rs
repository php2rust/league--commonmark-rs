//! Upstream: league/commonmark tests/unit/Parser/CursorTest.php

use php2rs_league_commonmark::parser::cursor::Cursor;
use rstest::rstest;

/// `getCharacter()`/`peek()` give `null` where PHP's `assertEquals` also
/// accepts `''`.
fn text(value: Option<&str>) -> String {
    value.unwrap_or("").to_owned()
}

/// `mb_substr($line, $index, 1)`.
fn mb_char(line: &str, index: usize) -> String {
    line.chars().skip(index).take(1).collect()
}

#[test]
fn testConstructor() {
    let cursor = Cursor::new("foo");
    assert_eq!(cursor.get_line(), "foo");
}

#[test]
fn testConstructorWithInvalidUTF8() {
    let error = Cursor::from_bytes(&[0xa5, 0xa5, 0xa5]).unwrap_err();
    assert_eq!(
        error.class(),
        "League\\CommonMark\\Exception\\UnexpectedEncodingException"
    );
}

#[rstest]
#[case("", 0, None)]
#[case(" ", 1, None)]
#[case("  ", 2, None)]
#[case("foo", 0, Some("f"))]
#[case(" foo", 1, Some("f"))]
#[case("  foo", 2, Some("f"))]
#[case("тест", 0, Some("т"))]
#[case(" т", 1, Some("т"))]
fn testGetNextNonSpacePosition(
    #[case] string: &str,
    #[case] expected_position: i64,
    #[case] _expected_character: Option<&str>,
) {
    let mut cursor = Cursor::new(string);
    let first = cursor.get_next_non_space_position();
    let second = cursor.get_next_non_space_position();
    assert_eq!((first, second), (expected_position, expected_position));
}

#[rstest]
#[case("", 0, None)]
#[case(" ", 1, None)]
#[case("  ", 2, None)]
#[case("foo", 0, Some("f"))]
#[case(" foo", 1, Some("f"))]
#[case("  foo", 2, Some("f"))]
#[case("тест", 0, Some("т"))]
#[case(" т", 1, Some("т"))]
fn testGetNextNonSpaceCharacter(
    #[case] string: &str,
    #[case] _expected_position: i64,
    #[case] expected_character: Option<&str>,
) {
    let mut cursor = Cursor::new(string);
    let first = cursor.get_next_non_space_character().map(str::to_owned);
    let second = cursor.get_next_non_space_character().map(str::to_owned);
    let expected = expected_character.map(str::to_owned);
    assert_eq!((first, second), (expected.clone(), expected));
}

#[test]
fn testGetNextNonSpacePositionAfterMultibyteCharacter() {
    let mut cursor = Cursor::new("é \t 中");
    cursor.advance();

    assert_eq!(cursor.get_next_non_space_position(), 4);
    assert_eq!(cursor.get_next_non_space_character(), Some("中"));
    assert_eq!(cursor.get_indent(), 4);
}

#[rstest]
#[case("", 0, 0)]
#[case(" ", 0, 1)]
#[case(" ", 1, 0)]
#[case("    ", 0, 4)]
#[case("    ", 1, 3)]
#[case("    ", 2, 2)]
#[case("    ", 3, 1)]
#[case("foo", 0, 0)]
#[case("foo", 1, 0)]
#[case(" foo", 0, 1)]
#[case(" foo", 1, 0)]
#[case("  foo", 0, 2)]
#[case("  foo", 1, 1)]
#[case("  foo", 2, 0)]
#[case("  foo", 3, 0)]
#[case("тест", 0, 0)]
#[case("тест", 1, 0)]
#[case(" тест", 0, 1)]
#[case(" тест", 1, 0)]
fn testGetIndent(#[case] string: &str, #[case] position: i64, #[case] expected: i64) {
    let mut cursor = Cursor::new(string);
    cursor.advance_by(position, false);
    assert_eq!(cursor.get_indent(), expected);
}

#[rstest]
#[case("", None, "")]
#[case("", Some(0), "")]
#[case("", Some(1), "")]
#[case("foo", None, "f")]
#[case("foo", Some(0), "f")]
#[case("foo", Some(1), "o")]
#[case(" тест ", Some(0), " ")]
#[case(" тест ", Some(1), "т")]
#[case(" тест ", Some(2), "е")]
#[case(" тест ", Some(3), "с")]
#[case(" тест ", Some(4), "т")]
#[case(" тест ", Some(5), " ")]
fn testGetCharacter(#[case] string: &str, #[case] index: Option<i64>, #[case] expected: &str) {
    let cursor = Cursor::new(string);
    assert_eq!(text(cursor.get_character(index)), expected);
}

#[rstest]
#[case("", None, "")]
#[case("", Some(0), "")]
#[case("", Some(1), "")]
#[case("foo", None, "f")]
#[case("foo", Some(0), "f")]
#[case("foo", Some(1), "o")]
#[case(" тест ", Some(0), " ")]
#[case(" тест ", Some(1), "т")]
#[case(" тест ", Some(2), "е")]
#[case(" тест ", Some(3), "с")]
#[case(" тест ", Some(4), "т")]
#[case(" тест ", Some(5), " ")]
fn testGetCurrentCharacter(
    #[case] string: &str,
    #[case] index: Option<i64>,
    #[case] expected: &str,
) {
    let mut cursor = Cursor::new(string);
    if let Some(index) = index {
        cursor.advance_by(index, false);
    }
    assert_eq!(text(cursor.get_current_character()), expected);
}

#[rstest]
#[case("", 0, "")]
#[case(" ", 0, "")]
#[case("", 99, "")]
#[case("foo", 0, "o")]
#[case("bar", 1, "r")]
#[case("тест ", 1, "с")]
fn testPeek(#[case] string: &str, #[case] position: i64, #[case] expected: &str) {
    let mut cursor = Cursor::new(string);
    cursor.advance_by(position, false);
    assert_eq!(text(cursor.peek(1)), expected);
}

#[rstest]
#[case("", true)]
#[case(" ", true)]
#[case("      ", true)]
#[case("foo", false)]
#[case("   foo", false)]
#[case("тест", false)]
fn testIsLineBlank(#[case] string: &str, #[case] expected: bool) {
    let mut cursor = Cursor::new(string);
    assert_eq!(cursor.is_blank(), expected);
}

#[rstest]
#[case("", 0, 0)]
#[case("", 1, 0)]
#[case("", 99, 0)]
#[case("foo", 0, 0)]
#[case("foo", 1, 1)]
#[case("foo", 2, 2)]
#[case("foo", 3, 3)]
#[case("foo", 9, 3)]
#[case("тест", 0, 0)]
#[case("тест", 1, 1)]
#[case("тест", 2, 2)]
#[case("тест", 3, 3)]
#[case("тест", 4, 4)]
#[case("тест", 9, 4)]
fn testAdvance(#[case] string: &str, #[case] advances: usize, #[case] expected: i64) {
    let mut cursor = Cursor::new(string);
    for _ in 0..advances {
        cursor.advance();
    }
    assert_eq!(cursor.get_position(), expected);
}

#[rstest]
#[case("", 0, 0)]
#[case("", 1, 0)]
#[case("", 99, 0)]
#[case("foo", 0, 0)]
#[case("foo", 1, 1)]
#[case("foo", 2, 2)]
#[case("foo", 3, 3)]
#[case("foo", 9, 3)]
#[case("тест", 0, 0)]
#[case("тест", 1, 1)]
#[case("тест", 2, 2)]
#[case("тест", 3, 3)]
#[case("тест", 4, 4)]
#[case("тест", 9, 4)]
#[case("aa\t1234", 7, 7)]
fn testAdvanceBy(#[case] string: &str, #[case] advance: i64, #[case] expected: i64) {
    let mut cursor = Cursor::new(string);
    cursor.advance_by(advance, false);
    assert_eq!(cursor.get_position(), expected);
}

#[test]
fn testBytePositionsAcrossMultibyteCharactersAndStateRestore() {
    let mut cursor = Cursor::new("Aé中😀Z");
    let mut byte_positions = Vec::new();
    for _ in 0..6 {
        byte_positions.push(cursor.get_byte_position());
        cursor.advance();
    }
    assert_eq!(byte_positions, [0, 1, 3, 6, 10, 11]);

    let mut cursor = Cursor::new("Aé中😀Z");
    cursor.advance_by(2, false);
    let state = cursor.save_state();
    cursor.advance_by(2, false);

    assert_eq!(cursor.get_byte_position(), 10);
    assert_eq!(cursor.get_previous_text(), "中😀");

    cursor.restore_state(state);

    assert_eq!(cursor.get_byte_position(), 3);
    assert_eq!(cursor.get_current_character(), Some("中"));
    assert_eq!(cursor.get_remainder(), "中😀Z");
}

#[test]
fn testBytePositionsAcrossCheckpointBoundaries() {
    let line = format!("{}é中{}😀", "a".repeat(63), "b".repeat(68));
    let mut cursor = Cursor::new(&line);

    // Read in a non-monotonic order.
    let mut expected = String::new();
    let mut actual = String::new();
    for i in 0..134_usize {
        let index = (i * 71) % 134;
        expected.push_str(&mb_char(&line, index));
        actual.push_str(&text(
            cursor.get_character(Some(i64::try_from(index).unwrap())),
        ));
    }
    assert_eq!(actual, expected);

    cursor.advance_by(63, false);
    let state = cursor.save_state();

    assert_eq!(cursor.get_byte_position(), 63);
    assert_eq!(cursor.get_current_character(), Some("é"));

    cursor.advance_by(70, false);
    assert_eq!(cursor.get_byte_position(), 136);
    assert_eq!(cursor.get_current_character(), Some("😀"));

    cursor.restore_state(state);
    assert_eq!(cursor.get_byte_position(), 63);
    assert!(cursor.get_remainder().starts_with("é中"));

    cursor.advance();
    assert_eq!(cursor.get_byte_position(), 65);
    cursor.advance();
    assert_eq!(cursor.get_byte_position(), 68);
}

/// PHP checks the memory limit; this port checks the same positions.
#[test]
fn testBytePositionMapHasBoundedMemoryOverhead() {
    let mut cursor = Cursor::new(&format!("é{}", "a".repeat(5_000_000)));

    assert_eq!(cursor.get_byte_position(), 0);

    cursor.advance_to_end();

    assert_eq!(cursor.get_byte_position(), 5_000_002);
}

#[test]
fn testMultibyteRemainderWithPartiallyConsumedTab() {
    let mut cursor = Cursor::new("é\t中");
    cursor.advance();
    cursor.advance_by(2, true);

    assert_eq!(cursor.get_position(), 1);
    assert_eq!(cursor.get_column(), 3);
    assert_eq!(cursor.get_remainder(), " 中");

    let state = cursor.save_state();
    assert_eq!(
        cursor.match_regex("/^ 中/u").unwrap().as_deref(),
        Some(" 中")
    );
    assert!(cursor.is_at_end());

    cursor.restore_state(state);
    assert_eq!(cursor.match_regex("/^ /u").unwrap().as_deref(), Some(" "));
    assert_eq!(cursor.get_position(), 2);
    assert_eq!(cursor.get_column(), 4);
    assert_eq!(cursor.get_remainder(), "中");
}

#[test]
fn testAdvanceByColumnsAcrossMultibyteCharactersAndTabs() {
    let mut cursor = Cursor::new(&format!("{}\t中🙂\tZ", "é".repeat(17)));
    cursor.advance_by(18, true);

    assert_eq!(cursor.get_position(), 17);
    assert_eq!(cursor.get_byte_position(), 34);
    assert_eq!(cursor.get_column(), 18);
    assert_eq!(cursor.get_remainder(), "  中🙂\tZ");

    cursor.advance_by(5, true);

    assert_eq!(cursor.get_position(), 20);
    assert_eq!(cursor.get_byte_position(), 42);
    assert_eq!(cursor.get_column(), 23);
    assert_eq!(cursor.get_remainder(), " Z");

    cursor.advance_by(10, false);

    assert!(cursor.is_at_end());
    assert_eq!(cursor.get_byte_position(), 44);
    assert_eq!(cursor.get_column(), 25);
}

#[test]
fn testAdvanceByZero() {
    let mut cursor = Cursor::new("foo bar");
    cursor.advance();
    assert_eq!(cursor.get_position(), 1);
    cursor.advance_by(0, false);
    assert_eq!(cursor.get_position(), 1);
}

#[test]
fn testAdvanceByColumnOffset() {
    let mut cursor = Cursor::new("1. \t\tthere");
    cursor.advance_by(3, false);

    assert_eq!(cursor.get_indent(), 5);
    assert_eq!(cursor.get_position(), 3);
    assert_eq!(cursor.get_column(), 3);

    cursor.advance_by(4, true);

    assert_eq!(cursor.get_indent(), 1);
    assert_eq!(cursor.get_position(), 4);
    assert_eq!(cursor.get_column(), 7);
}

#[rstest]
#[case("", 0, 0)]
#[case(" ", 0, 1)]
#[case(" ", 1, 0)]
#[case("  ", 0, 2)]
#[case("  ", 1, 1)]
#[case("  ", 2, 0)]
#[case("foo bar", 0, 0)]
#[case("foo bar", 3, 1)]
#[case("foo bar", 4, 0)]
#[case("это тест", 0, 0)]
#[case("это тест", 3, 1)]
#[case("это тест", 4, 0)]
#[case("\tbar", 0, 1)]
#[case("  \n  \n  ", 0, 2)]
#[case("  \n  \n  ", 1, 1)]
#[case("  \n  \n  ", 2, 0)]
#[case("  \n  \n  ", 3, 2)]
#[case("  \n  \n  ", 4, 1)]
fn testAdvanceToNextNonSpace(#[case] subject: &str, #[case] start: i64, #[case] expected: i64) {
    let mut cursor = Cursor::new(subject);
    cursor.advance_by(start, false);

    let advanced = cursor.advance_to_next_non_space_or_tab();
    let position = cursor.get_position();
    let next = cursor.get_next_non_space_position();
    let indent = cursor.get_indent();
    assert_eq!((advanced, next, indent), (expected, position, 0));
}

#[rstest]
#[case("", 0, 0)]
#[case(" ", 0, 1)]
#[case(" ", 1, 0)]
#[case("  ", 0, 2)]
#[case("  ", 1, 1)]
#[case("  ", 2, 0)]
#[case("foo bar", 0, 0)]
#[case("foo bar", 3, 1)]
#[case("foo bar", 4, 0)]
#[case("это тест", 0, 0)]
#[case("это тест", 3, 1)]
#[case("это тест", 4, 0)]
#[case("\tbar", 0, 0)]
#[case("  \n  \n  ", 0, 5)]
#[case("  \n  \n  ", 1, 4)]
#[case("  \n  \n  ", 2, 3)]
#[case("  \n  \n  ", 3, 5)]
#[case("  \n  \n  ", 4, 4)]
fn testAdvanceToNextNonSpaceOrNewline(
    #[case] subject: &str,
    #[case] start: i64,
    #[case] expected: i64,
) {
    let mut cursor = Cursor::new(subject);
    cursor.advance_by(start, false);
    assert_eq!(cursor.advance_to_next_non_space_or_newline(), expected);
}

#[rstest]
#[case(" ", 0, " ")]
#[case("  ", 0, "  ")]
#[case("  ", 1, " ")]
#[case("foo bar", 0, "foo bar")]
#[case("foo bar", 2, "o bar")]
#[case("это тест", 1, "то тест")]
fn testGetRemainder(#[case] string: &str, #[case] position: i64, #[case] expected: &str) {
    let mut cursor = Cursor::new(string);
    cursor.advance_by(position, false);
    assert_eq!(cursor.get_remainder(), expected);
}

/// The data provider's `$advanceBy`: `null`, `false` or a number.
#[derive(Debug, Clone, Copy)]
enum AdvanceBy {
    /// `null`: `advance()`.
    Advance,
    /// `false`: nothing.
    Nothing,
    /// `advanceBy($n)`.
    By(i64),
}

#[rstest]
#[case("", AdvanceBy::Nothing, true)]
#[case(" ", AdvanceBy::By(0), false)]
#[case(" ", AdvanceBy::Advance, true)]
#[case(" ", AdvanceBy::By(1), true)]
#[case("foo", AdvanceBy::By(2), false)]
#[case("foo", AdvanceBy::By(3), true)]
#[case("тест", AdvanceBy::By(4), true)]
fn testIsAtEnd(#[case] string: &str, #[case] advance_by: AdvanceBy, #[case] expected: bool) {
    let mut cursor = Cursor::new(string);
    match advance_by {
        AdvanceBy::Advance => cursor.advance(),
        AdvanceBy::By(n) => cursor.advance_by(n, false),
        AdvanceBy::Nothing => {}
    }
    assert_eq!(cursor.is_at_end(), expected);
}

#[rstest]
#[case("this is a test", "/[aeiou]s/", 0, 4, "is")]
#[case("this is a test", "/[aeiou]s/", 2, 4, "is")]
#[case("this is a test", "/[aeiou]s/", 3, 7, "is")]
#[case("this is a test", "/[aeiou]s/", 9, 13, "es")]
#[case("Это тест", "/т/u", 0, 2, "т")]
#[case("Это тест", "/т/u", 1, 2, "т")]
#[case("Это тест", "/т/u", 2, 5, "т")]
fn testMatch(
    #[case] string: &str,
    #[case] regex: &str,
    #[case] initial: i64,
    #[case] expected_position: i64,
    #[case] expected: &str,
) {
    let mut cursor = Cursor::new(string);
    cursor.advance_by(initial, false);
    let result = cursor.match_regex(regex).unwrap();
    assert_eq!(
        (result.as_deref(), cursor.get_position()),
        (Some(expected), expected_position)
    );
}

#[rstest]
#[case::leading_caret("abcdef", "/^bc/", 1, 3, Some("bc"))]
#[case::caret_inside_a_group("abcdef", "/(?:^)bc/", 1, 3, Some("bc"))]
#[case::caret_after_an_inline_flag("abcdef", "/(?i)^bc/", 1, 3, Some("bc"))]
#[case::caret_in_a_character_class("abcdef", "/^[^x]c?/", 1, 3, Some("bc"))]
#[case::caret_in_an_alternation("abcdef", "/^zz|^bc/", 1, 3, Some("bc"))]
#[case::caret_after_a_zero_width_escape("abcdef", "/\\G^bc/", 1, 3, Some("bc"))]
#[case::bracket_style_delimiters("abcdef", "[^bc]", 1, 3, Some("bc"))]
#[case::word_boundary("abcdef", "/\\bbc/", 1, 3, Some("bc"))]
#[case::word_boundary_after_leading_caret("foobar", "/^\\b\\w+/", 3, 6, Some("bar"))]
#[case::word_non_boundary("abcdef", "/\\Bbc/", 1, 1, None)]
#[case::word_boundary_mid_word("aaa bbb", "/\\b\\w+/", 2, 3, Some("a"))]
#[case::negative_lookbehind("abcdef", "/(?<![a-z])bc/", 1, 3, Some("bc"))]
#[case::positive_lookbehind("abcdef", "/(?<=a)bc/", 1, 1, None)]
#[case::subject_anchor("abcdef", "/\\Abc/", 1, 3, Some("bc"))]
#[case::named_group("abcdef", "/^(?<n>bc)/", 1, 3, Some("bc"))]
#[case::leading_caret_multiline("ab\ncd", "/^cd/m", 1, 5, Some("cd"))]
#[case::leading_caret_multiline_from_position_zero("ab\ncd", "/^cd/m", 0, 5, Some("cd"))]
#[case::unanchored_multiline("abcdef", "/c{1,3}/m", 1, 3, Some("c"))]
#[case::multibyte_leading_caret("Это тест", "/^то/u", 1, 3, Some("то"))]
#[case::multibyte_word_boundary("Это тест", "/\\bтест/u", 1, 8, Some("тест"))]
#[case::multibyte_subject_anchor("ёxyz", "/\\Axyz/u", 1, 4, Some("xyz"))]
#[case::match_spanning_a_tab("a\tbcd", "/\\A\\tbc/", 1, 4, Some("\tbc"))]
#[case::tab_mid_match("ab\tcd", "/\\Ab\\tc/", 1, 4, Some("b\tc"))]
#[case::x_mode_comment_hiding_a_bracket("xbarz", "/#[\n^bar|]/x", 1, 4, Some("bar"))]
#[case::inline_comment_hiding_a_bracket("xbarz", "/(?#[)^bar|]/", 1, 4, Some("bar"))]
#[case::quoted_text_resembling_a_class("xbc]", "/\\Q[\\E|^bc]/", 1, 4, Some("bc]"))]
fn testMatchTreatsTheCursorAsTheStartOfTheSubject(
    #[case] string: &str,
    #[case] regex: &str,
    #[case] initial: i64,
    #[case] expected_position: i64,
    #[case] expected: Option<&str>,
) {
    let mut cursor = Cursor::new(string);
    cursor.advance_by(initial, false);
    let result = cursor.match_regex(regex).unwrap();
    assert_eq!(
        (result.as_deref(), cursor.get_position()),
        (expected, expected_position)
    );
}

#[rstest]
#[case::cursor_anchor("abcdef", "/\\Gbc/", 1, 3, Some("bc"))]
#[case::cursor_anchor_no_match("abcdef", "/\\Gzz/", 1, 1, None)]
#[case::caret_in_a_character_class(
    "x[foo]",
    "/\\G\\[(?:[^\\\\\\[\\]]|\\\\.){0,1000}\\]/",
    1,
    6,
    Some("[foo]")
)]
#[case::class_bracket_and_caret_literals("xa^b", "/\\G[\\]^_]/", 2, 3, Some("^"))]
#[case::end_anchor("ab***", "/\\G(?:\\*[ \\t]*){3,}$/", 2, 5, Some("***"))]
#[case::lookahead("  ```php", "/\\G[ \\t]*(?:`{3,}+(?!.*`)|~{3,})/", 0, 5, Some("  ```"))]
#[case::unanchored_scan_ahead("a `` b", "/`{1,40}/m", 1, 4, Some("``"))]
#[case::unanchored_empty_match("abc", "/z?/", 1, 1, Some(""))]
#[case::multibyte_cursor_anchor("Это тест", "/\\Gто/u", 1, 3, Some("то"))]
#[case::multibyte_scan_ahead("и `` б", "/`{1,40}/m", 1, 4, Some("``"))]
fn testMatchInPlaceMatchesLikeMatchForCursorAnchoredPatterns(
    #[case] string: &str,
    #[case] regex: &str,
    #[case] initial: i64,
    #[case] expected_position: i64,
    #[case] expected: Option<&str>,
) {
    let mut cursor = Cursor::new(string);
    cursor.advance_by(initial, false);
    let in_place = cursor.match_in_place(regex).unwrap();
    let in_place_position = cursor.get_position();

    let mut via_remainder = Cursor::new(string);
    via_remainder.advance_by(initial, false);
    let remainder = via_remainder.match_regex(regex).unwrap();

    assert_eq!(
        (
            in_place.as_deref(),
            in_place_position,
            remainder.as_deref(),
            via_remainder.get_position()
        ),
        (expected, expected_position, expected, expected_position)
    );
}

#[rstest]
#[case::caret_means_start_of_line("abcdef", "/^bc/", 1, 1, None)]
#[case::subject_anchor_means_start_of_line("abcdef", "/\\Abc/", 1, 1, None)]
#[case::caret_under_m_matches_line_starts("ab\ncd", "/^cd/m", 1, 5, Some("cd"))]
#[case::word_boundary_sees_preceding_char("foobar", "/\\G\\b\\w+/", 3, 3, None)]
#[case::lookbehind_sees_preceding_char("abcdef", "/(?<=a)bc/", 1, 3, Some("bc"))]
fn testMatchInPlaceTreatsTheCursorAsAPositionWithinTheLine(
    #[case] string: &str,
    #[case] regex: &str,
    #[case] initial: i64,
    #[case] expected_position: i64,
    #[case] expected: Option<&str>,
) {
    let mut cursor = Cursor::new(string);
    cursor.advance_by(initial, false);
    let result = cursor.match_in_place(regex).unwrap();
    assert_eq!(
        (result.as_deref(), cursor.get_position()),
        (expected, expected_position)
    );
}

#[test]
fn testMatchInPlaceWithPartiallyConsumedTab() {
    let mut cursor = Cursor::new("\tfoo");
    cursor.advance_by(1, true);

    assert_eq!(
        cursor.match_in_place("/\\G +f/").unwrap().as_deref(),
        Some("   f")
    );
    assert_eq!(cursor.get_position(), 2);
}

#[rstest]
#[case("Hello", 0, Some(2), "He")]
#[case("Hello", 1, Some(3), "ell")]
#[case("Hello", 1, None, "ello")]
#[case("Aé中😀Z", 1, None, "é中😀Z")]
#[case("Aé中😀Z", 2, Some(99), "中😀Z")]
#[case("Aé中😀Z", 5, None, "")]
#[case("Aé中😀Z", 99, Some(2), "")]
#[case("Aé中😀Z", -2, None, "😀Z")]
#[case("Aé中😀Z", -4, Some(2), "é中")]
#[case("Aé中😀Z", 1, Some(-1), "é中😀")]
#[case("Это тест", 1, Some(-1), "то тес")]
fn testGetSubstring(
    #[case] string: &str,
    #[case] start: i64,
    #[case] length: Option<i64>,
    #[case] expected: &str,
) {
    let cursor = Cursor::new(string);
    assert_eq!(cursor.get_substring(start, length), expected);
}
