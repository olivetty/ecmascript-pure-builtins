// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT

//! `QuoteJSONString` and the text of a tree.

use crate::number::to_string;
use super::parse::properties;
use super::JsonValue;

fn push_ascii(out: &mut Vec<u16>, s: &str) {
    for b in s.bytes() {
        out.push(b as u16);
    }
}

fn push_escape(out: &mut Vec<u16>, u: u16) {
    let digits = b"0123456789abcdef";
    out.push(0x5C);
    out.push(0x75);
    out.push(digits[(u >> 12) as usize & 15] as u16);
    out.push(digits[(u >> 8) as usize & 15] as u16);
    out.push(digits[(u >> 4) as usize & 15] as u16);
    out.push(digits[u as usize & 15] as u16);
}

/// `QuoteJSONString(value)` (ECMA-262, 25.5.2.3): the string in double quotes, with `"` and `\` and the control
/// characters escaped, and each surrogate that has no partner written as `\udXXX` so that the text is well-formed.
pub fn quote(value: &[u16]) -> Vec<u16> {
    let mut out: Vec<u16> = Vec::with_capacity(value.len() + 2);
    out.push(0x22);
    let mut i = 0;
    while i < value.len() {
        let u = value[i];
        i += 1;
        match u {
            0x08 => push_ascii(&mut out, "\\b"),
            0x09 => push_ascii(&mut out, "\\t"),
            0x0A => push_ascii(&mut out, "\\n"),
            0x0C => push_ascii(&mut out, "\\f"),
            0x0D => push_ascii(&mut out, "\\r"),
            0x22 => push_ascii(&mut out, "\\\""),
            0x5C => push_ascii(&mut out, "\\\\"),
            _ => {
                if u < 0x20 {
                    push_escape(&mut out, u);
                } else if u >= 0xD800 && u < 0xDC00 && i < value.len() && value[i] >= 0xDC00 && value[i] < 0xE000 {
                    out.push(u);
                    out.push(value[i]);
                    i += 1;
                } else if u >= 0xD800 && u < 0xE000 {
                    push_escape(&mut out, u);
                } else {
                    out.push(u);
                }
            }
        }
    }
    out.push(0x22);
    out
}

/// A container that is being written: its members and how many are done.
enum Writing<'a> {
    Array(&'a [JsonValue], usize),
    Object(Vec<(&'a [u16], &'a JsonValue)>, usize),
}

fn newline(out: &mut Vec<u16>, gap: &[u16], depth: usize) {
    out.push(0x0A);
    let mut d = 0;
    while d < depth {
        out.extend_from_slice(gap);
        d += 1;
    }
}

/// Writes a value that is a leaf (or an empty container) and says so, or opens a container and returns it.
fn open<'a>(out: &mut Vec<u16>, value: &'a JsonValue) -> Option<Writing<'a>> {
    match value {
        JsonValue::Null => push_ascii(out, "null"),
        JsonValue::Bool(true) => push_ascii(out, "true"),
        JsonValue::Bool(false) => push_ascii(out, "false"),
        JsonValue::Number(n) => {
            if n.is_finite() {
                push_ascii(out, &to_string(*n));
            } else {
                push_ascii(out, "null");
            }
        }
        JsonValue::String(s) => out.extend_from_slice(&quote(s)),
        JsonValue::Array(items) => {
            if items.is_empty() {
                push_ascii(out, "[]");
            } else {
                out.push(0x5B);
                return Some(Writing::Array(items, 0));
            }
        }
        JsonValue::Object(pairs) => {
            let props = properties(pairs);
            if props.is_empty() {
                push_ascii(out, "{}");
            } else {
                out.push(0x7B);
                return Some(Writing::Object(props, 0));
            }
        }
    }
    None
}

/// `JSON.stringify(value, null, gap)` for a tree: `gap` is the indentation (already cut to 10 units, as the language
/// does; empty for none). Not a number that is finite is `null`, as in the language.
pub fn stringify(value: &JsonValue, gap: &[u16]) -> Vec<u16> {
    let mut out: Vec<u16> = Vec::new();
    let mut stack: Vec<Writing> = Vec::new();
    if let Some(w) = open(&mut out, value) {
        stack.push(w);
    }
    while !stack.is_empty() {
        let depth = stack.len();
        let next: Option<&JsonValue>;
        match stack.last_mut() {
            Some(Writing::Array(items, done)) => {
                if *done > 0 && *done < items.len() {
                    out.push(0x2C);
                }
                if *done < items.len() {
                    if !gap.is_empty() {
                        newline(&mut out, gap, depth);
                    }
                    next = Some(&items[*done]);
                    *done += 1;
                } else {
                    if !gap.is_empty() {
                        newline(&mut out, gap, depth - 1);
                    }
                    out.push(0x5D);
                    next = None;
                }
            }
            Some(Writing::Object(props, done)) => {
                if *done > 0 && *done < props.len() {
                    out.push(0x2C);
                }
                if *done < props.len() {
                    if !gap.is_empty() {
                        newline(&mut out, gap, depth);
                    }
                    out.extend_from_slice(&quote(props[*done].0));
                    out.push(0x3A);
                    if !gap.is_empty() {
                        out.push(0x20);
                    }
                    next = Some(props[*done].1);
                    *done += 1;
                } else {
                    if !gap.is_empty() {
                        newline(&mut out, gap, depth - 1);
                    }
                    out.push(0x7D);
                    next = None;
                }
            }
            None => break,
        }
        match next {
            Some(v) => {
                if let Some(w) = open(&mut out, v) {
                    stack.push(w);
                }
            }
            None => {
                stack.pop();
            }
        }
    }
    out
}
