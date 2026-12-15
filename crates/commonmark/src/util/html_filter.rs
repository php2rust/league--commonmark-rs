//! `HtmlFilter`: what to do with raw HTML (allow, escape, strip).
//!
//! Upstream: league/commonmark src/Util/HtmlFilter.php

use crate::exception::{Error, Result};

/// `HtmlFilter::ALLOW`: return the entire string as-is.
pub const ALLOW: &str = "allow";
/// `HtmlFilter::ESCAPE`: escape the entire string so any HTML/JS won't be
/// interpreted as such.
pub const ESCAPE: &str = "escape";
/// `HtmlFilter::STRIP`: return an empty string.
pub const STRIP: &str = "strip";

/// `HtmlFilter::filter($html, $filter)`.
pub fn filter(html: &str, filter: &str) -> Result<String> {
    match filter {
        STRIP => Ok(String::new()),
        // htmlspecialchars($html, ENT_NOQUOTES)
        ESCAPE => {
            let mut out = String::with_capacity(html.len());
            for c in html.chars() {
                match c {
                    '&' => out.push_str("&amp;"),
                    '<' => out.push_str("&lt;"),
                    '>' => out.push_str("&gt;"),
                    c => out.push(c),
                }
            }
            Ok(out)
        }
        ALLOW => Ok(html.to_owned()),
        _ => Err(Error::InvalidArgument(format!(
            "Invalid filter provided: \"{filter}\""
        ))),
    }
}
