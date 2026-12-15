//! `preg_match()`, `preg_replace()` and `preg_replace_callback()` over
//! php2rust-regex, with each pattern compiled once per thread.
//!
//! Upstream: none

use std::cell::RefCell;
use std::collections::HashMap;
use std::{mem, str};

use php2rust_regex::{Groups, Pcre};

use crate::exception::{Error, Result};

thread_local! {
    static CACHE: RefCell<HashMap<String, Pcre>> = RefCell::new(HashMap::new());
}

/// Runs `f` with the compiled `pattern`.
fn with_pattern<T>(pattern: &str, f: impl FnOnce(&Pcre) -> Result<T>) -> Result<T> {
    let cached = CACHE.with(|cache| cache.borrow().get(pattern).cloned());
    let compiled = if let Some(compiled) = cached {
        compiled
    } else {
        let compiled = Pcre::new(pattern.as_bytes()).map_err(|e| Error::Php {
            class: "Error",
            message: format!("{e} ({pattern})"),
        })?;
        CACHE.with(|cache| {
            cache
                .borrow_mut()
                .insert(pattern.to_owned(), compiled.clone())
        });
        compiled
    };
    f(&compiled)
}

fn match_error(e: &php2rust_regex::MatchError) -> Error {
    Error::Php {
        class: "Error",
        message: e.0.clone(),
    }
}

/// `preg_match($pattern, $subject, $m, PREG_OFFSET_CAPTURE, $offset)`:
/// the byte ranges of the groups of the first match.
///
/// php2rust-regex anchors `\G` at the start of the subject only, so for a
/// pattern with `\G` and an offset the subject is matched from the offset
/// on and the ranges are moved back. The `\G` patterns of this crate have
/// no look-behind and no `^`, so this matches what PHP matches.
pub fn match_at(pattern: &str, subject: &str, offset: usize) -> Result<Option<Groups>> {
    if offset > 0 && pattern.contains("\\G") {
        let Some(rest) = subject.get(offset..) else {
            return Ok(None);
        };
        return Ok(match_at(pattern, rest, 0)?.map(|groups| {
            groups
                .into_iter()
                .map(|g| g.map(|(s, e)| (s + offset, e + offset)))
                .collect()
        }));
    }
    with_pattern(pattern, |p| {
        p.captures_from(subject.as_bytes(), offset)
            .map_err(|e| match_error(&e))
    })
}

/// `preg_match($pattern, $subject) === 1`.
pub fn is_match(pattern: &str, subject: &str) -> Result<bool> {
    Ok(match_at(pattern, subject, 0)?.is_some())
}

/// `preg_match($pattern, $subject, $m)`: the texts of the groups of the
/// first match (`None` for a group that did not take part).
pub fn captures(pattern: &str, subject: &str) -> Result<Option<Vec<Option<String>>>> {
    Ok(match_at(pattern, subject, 0)?.map(|groups| {
        groups
            .iter()
            .map(|g| g.and_then(|(s, e)| subject.get(s..e)).map(str::to_owned))
            .collect()
    }))
}

/// The whole match's text and byte offset.
pub fn find(pattern: &str, subject: &str, offset: usize) -> Result<Option<(String, usize)>> {
    Ok(match_at(pattern, subject, offset)?.and_then(|groups| {
        let (s, e) = groups.first().copied().flatten()?;
        Some((subject.get(s..e)?.to_owned(), s))
    }))
}

/// `preg_replace($pattern, $replacement, $subject)`.
pub fn replace(pattern: &str, replacement: &str, subject: &str) -> Result<String> {
    with_pattern(pattern, |p| {
        let replaced = p
            .replace(subject.as_bytes(), replacement.as_bytes())
            .map_err(|e| match_error(&e))?;
        Ok(String::from_utf8_lossy(&replaced).into_owned())
    })
}

/// `preg_replace_callback($pattern, $callback, $subject)`.
pub fn replace_callback(
    pattern: &str,
    subject: &str,
    mut callback: impl FnMut(&[Option<&str>]) -> String,
) -> Result<String> {
    with_pattern(pattern, |p| {
        let replaced = p
            .replace_callback(subject.as_bytes(), |groups| {
                let texts: Vec<Option<&str>> = groups
                    .iter()
                    .map(|g| g.and_then(|b| str::from_utf8(b).ok()))
                    .collect();
                callback(&texts).into_bytes()
            })
            .map_err(|e| match_error(&e))?;
        Ok(String::from_utf8_lossy(&replaced).into_owned())
    })
}

/// `preg_split('/\s+/', $subject)`: the parts between runs of ASCII white
/// space, empty parts at both ends included.
pub fn split_whitespace(subject: &str) -> Vec<String> {
    let is_space = |c: char| matches!(c, ' ' | '\t' | '\n' | '\u{b}' | '\u{c}' | '\r');
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut after_space = false;
    for c in subject.chars() {
        if is_space(c) {
            if !after_space {
                parts.push(mem::take(&mut current));
                after_space = true;
            }
        } else {
            after_space = false;
            current.push(c);
        }
    }
    parts.push(current);
    parts
}

/// Every match of `pattern` in `subject`, as `preg_replace_callback()`
/// visits them: the byte ranges of the groups of each match.
///
/// # Errors
///
/// When the pattern does not compile or matching fails part-way (PHP's
/// `null` result).
pub fn match_all(pattern: &str, subject: &str) -> Result<Vec<Groups>> {
    with_pattern(pattern, |p| {
        let mut found = Vec::new();
        let mut pos = 0;
        while pos <= subject.len() {
            let Some(groups) = p
                .captures_from(subject.as_bytes(), pos)
                .map_err(|e| match_error(&e))?
            else {
                break;
            };
            let Some((start, end)) = groups.first().copied().flatten() else {
                break;
            };
            pos = if end == start {
                // An empty match: go on after the next character.
                subject[end..]
                    .chars()
                    .next()
                    .map_or(end + 1, |c| end + c.len_utf8())
            } else {
                end
            };
            found.push(groups);
        }
        Ok(found)
    })
}
