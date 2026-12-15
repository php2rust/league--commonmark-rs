//! PHP's string functions as league/commonmark calls them.
//!
//! `trim()`, `mb_strtolower()`, `mb_convert_case(.., MB_CASE_FOLD)`,
//! `mb_substr()`, and the Unicode classes of its `/u` patterns (`\s`,
//! `\pL`, `\p{P}` ...). Case mapping and general categories come from ICU4X.
//!
//! Upstream: none

use icu_casemap::CaseMapper;
use icu_locale_core::LanguageIdentifier;
use icu_properties::CodePointMapData;
use icu_properties::props::{GeneralCategory, GeneralCategoryGroup};

/// `trim($s)`: strips `" \t\n\r\0\x0B"` at both ends.
pub fn trim(s: &str) -> &str {
    s.trim_matches(|c| matches!(c, ' ' | '\t' | '\n' | '\r' | '\0' | '\x0B'))
}

/// `mb_strtolower($s, 'UTF-8')`: full lowercase mapping.
pub fn strtolower(s: &str) -> String {
    CaseMapper::new()
        .lowercase_to_string(s, &LanguageIdentifier::UNKNOWN)
        .into_owned()
}

/// `mb_strtoupper($s, 'UTF-8')`: full uppercase mapping.
pub fn strtoupper(s: &str) -> String {
    CaseMapper::new()
        .uppercase_to_string(s, &LanguageIdentifier::UNKNOWN)
        .into_owned()
}

/// `mb_convert_case($s, MB_CASE_FOLD, 'UTF-8')`: full case folding.
pub fn case_fold(s: &str) -> String {
    CaseMapper::new().fold_string(s).into_owned()
}

/// `mb_strlen($s, 'UTF-8')`.
pub fn strlen(s: &str) -> i64 {
    i64::try_from(s.chars().count()).unwrap_or(i64::MAX)
}

/// `mb_substr($s, $start, $length, 'UTF-8')`, negative start and length
/// counted from the end.
pub fn substr(s: &str, start: i64, length: Option<i64>) -> String {
    let len = strlen(s);
    let start = if start < 0 {
        (len + start).max(0)
    } else {
        start.min(len)
    };
    let end = match length {
        None => len,
        Some(l) if l < 0 => (len + l).max(start),
        Some(l) => start.saturating_add(l).min(len),
    };
    if end <= start {
        return String::new();
    }
    s.chars()
        .skip(usize::try_from(start).unwrap_or(0))
        .take(usize::try_from(end - start).unwrap_or(0))
        .collect()
}

fn category(c: char) -> GeneralCategory {
    CodePointMapData::<GeneralCategory>::new().get(c)
}

/// `\s` under `/u` (PCRE2 with UCP): a Unicode white space character.
pub const fn is_pcre_space(c: char) -> bool {
    c.is_whitespace()
}

/// `\pL`.
pub fn is_letter(c: char) -> bool {
    GeneralCategoryGroup::Letter.contains(category(c))
}

/// `\pZ`.
pub fn is_separator(c: char) -> bool {
    GeneralCategoryGroup::Separator.contains(category(c))
}

/// `[\p{P}\p{S}]`.
pub fn is_punctuation_or_symbol(c: char) -> bool {
    let gc = category(c);
    GeneralCategoryGroup::Punctuation.contains(gc) || GeneralCategoryGroup::Symbol.contains(gc)
}

/// `[\p{L}\p{Nd}\p{Nl}\p{M}]`.
pub fn is_letter_digit_or_mark(c: char) -> bool {
    let gc = category(c);
    GeneralCategoryGroup::Letter.contains(gc)
        || gc == GeneralCategory::DecimalNumber
        || gc == GeneralCategory::LetterNumber
        || GeneralCategoryGroup::Mark.contains(gc)
}
