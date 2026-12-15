//! `Xml`: escaping for XML and HTML attribute values.
//!
//! Upstream: league/commonmark src/Util/Xml.php

/// `Xml::escape($string)`: `& < > "` as entities.
pub fn escape(string: &str) -> String {
    let mut out = String::with_capacity(string.len());
    for c in string.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
    out
}
