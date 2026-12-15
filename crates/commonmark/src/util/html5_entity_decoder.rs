//! `Html5EntityDecoder`: one entity or numeric character reference to its
//! characters.
//!
//! Upstream: league/commonmark src/Util/Html5EntityDecoder.php

use std::collections::HashMap;
use std::sync::LazyLock;

/// The HTML5 named references: the name (without `&` and `;`) to its
/// characters.
static ENTITIES: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
    include_str!("../../data/html5_entities.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| {
            let (name, code_points) = line.split_once('\t')?;
            let characters: Option<String> = code_points
                .split(' ')
                .map(|hex| u32::from_str_radix(hex, 16).ok().and_then(char::from_u32))
                .collect();
            Some((name.to_owned(), characters?))
        })
        .collect()
});

/// `html_entity_decode($string, ENT_QUOTES | ENT_HTML5, 'UTF-8')` for one
/// named reference `&name;`: its characters, or the text unchanged.
pub fn html_entity_decode_html5(entity: &str) -> String {
    entity
        .strip_prefix('&')
        .and_then(|name| name.strip_suffix(';'))
        .and_then(|name| ENTITIES.get(name))
        .map_or_else(|| entity.to_owned(), Clone::clone)
}

/// `Html5EntityDecoder`.
#[derive(Debug, Clone, Copy)]
pub struct Html5EntityDecoder;

impl Html5EntityDecoder {
    /// `decode($entity)`.
    pub fn decode(entity: &str) -> String {
        let Some(body) = entity.strip_suffix(';') else {
            return entity.to_owned();
        };

        if let Some(number) = body.strip_prefix("&#") {
            if let Some(hex) = number.strip_prefix(['x', 'X']) {
                return Self::from_hex(hex);
            }

            return Self::from_decimal(number);
        }

        html_entity_decode_html5(entity)
    }

    /// `fromDecimal($number)`.
    fn from_decimal(number: &str) -> String {
        Self::from_number(number.bytes().fold(0u128, |n, d| {
            n.saturating_mul(10)
                .saturating_add(u128::from(d.wrapping_sub(b'0')))
        }))
    }

    /// `fromHex($hexChars)`: `hexdec()` skips what is not a hex digit.
    fn from_hex(hex_chars: &str) -> String {
        Self::from_number(
            hex_chars
                .chars()
                .filter_map(|c| c.to_digit(16))
                .fold(0u128, |n, d| {
                    n.saturating_mul(16).saturating_add(u128::from(d))
                }),
        )
    }

    // Per the spec, NULL, surrogates and anything beyond U+10FFFF become
    // U+FFFD.
    fn from_number(number: u128) -> String {
        u32::try_from(number)
            .ok()
            .filter(|&n| n > 0 && n <= 0x0010_ffff)
            .and_then(char::from_u32)
            .unwrap_or('\u{FFFD}')
            .to_string()
    }
}
