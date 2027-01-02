//! `UrlEncoder`: percent-encodes a link destination, keeping valid
//! escapes.
//!
//! Upstream: league/commonmark src/Util/UrlEncoder.php

use std::fmt::Write as _;
use std::str;

use php2rs_compatibility_tools::value::url::rawurlencode;

use super::preg;
use crate::exception::{Error, Result};

/// Whether an ASCII byte is kept as-is (`ENCODE_CACHE` holds it, not a
/// `%XX` escape).
const fn is_kept(b: u8) -> bool {
    matches!(b,
        b'!' | b'#' | b'$' | b'&' | b'\'' | b'(' | b')' | b'*' | b'+' | b',' | b'-' | b'.' | b'/'
        | b'0'..=b'9' | b':' | b';' | b'=' | b'?' | b'@' | b'A'..=b'Z' | b'_' | b'a'..=b'z' | b'~')
}

/// The encoded brackets around an IPv6 host.
const ENCODED_IPV6_HOST: &str = r"~^(?:[a-z][a-z0-9+.-]*+:)?//(?:[^/?#@]*+@)?\K%5B([0-9a-f]*+:[0-9a-f:.]++)%5D(?=(?::\d*)?(?:[/?#]|$))~iD";

/// `UrlEncoder::unescapeAndEncode($uri)`.
pub fn unescape_and_encode(uri: &str) -> String {
    // Optimization: if the URL only includes characters we know will be kept
    // as-is, then just return the URL as-is.
    if !uri.is_empty()
        && uri
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"~!@#$&*()-_=+;:,./?".contains(&b))
    {
        return uri.to_owned();
    }

    let mut result = String::with_capacity(uri.len());

    let chars: Vec<char> = uri.chars().collect();

    let l = chars.len();
    let mut i = 0;
    while i < l {
        let code = chars[i];
        if code == '%'
            && i + 2 < l
            && chars[i + 1].is_ascii_hexdigit()
            && chars[i + 2].is_ascii_hexdigit()
        {
            result.push('%');
            result.push(chars[i + 1]);
            result.push(chars[i + 2]);
            i += 3;
            continue;
        }

        if code.is_ascii() {
            let b = code as u8;
            if is_kept(b) {
                result.push(code);
            } else {
                let _ = write!(result, "%{b:02X}");
            }
        } else {
            let mut buf = [0; 4];
            result.push_str(&String::from_utf8_lossy(&rawurlencode(
                code.encode_utf8(&mut buf).as_bytes(),
            )));
        }
        i += 1;
    }

    // Browsers reject a URL if the brackets around an IPv6 host are encoded, as
    // in "http://%5B::1%5D/"
    preg::replace(ENCODED_IPV6_HOST, "[$1]", &result).unwrap_or(result)
}

/// `UrlEncoder::unescapeAndEncode($uri)` for bytes.
///
/// # Errors
///
/// `UnexpectedEncodingException` when the bytes are not UTF-8.
pub fn unescape_and_encode_bytes(uri: &[u8]) -> Result<String> {
    str::from_utf8(uri).map(unescape_and_encode).map_err(|_| {
        Error::UnexpectedEncoding("Unexpected encoding - UTF-8 or ASCII was expected".to_owned())
    })
}
