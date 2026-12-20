// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT

//! The parser of JSON text: a loop with a stack of the open arrays and objects.

use crate::number::string_to_number;
use super::{JsonError, JsonValue, MAX_DEPTH};
use std::collections::HashMap;

/// An array or an object that is being read.
enum Open {
    Array(Vec<JsonValue>),
    /// The pairs so far, and the key whose value is being read.
    Object(Vec<(Vec<u16>, JsonValue)>, Vec<u16>),
}

fn skip_space(text: &[u16], mut i: usize) -> usize {
    while i < text.len() && (text[i] == 0x20 || text[i] == 0x09 || text[i] == 0x0A || text[i] == 0x0D) {
        i += 1;
    }
    i
}

fn hex_digit(u: u16) -> Option<u16> {
    match u {
        0x30..=0x39 => Some(u - 0x30),
        0x41..=0x46 => Some(u - 0x41 + 10),
        0x61..=0x66 => Some(u - 0x61 + 10),
        _ => None,
    }
}

/// The string whose opening quote is at `start`: its units, and the index after the closing quote.
fn read_string(text: &[u16], start: usize) -> Result<(Vec<u16>, usize), JsonError> {
    let mut out: Vec<u16> = Vec::new();
    let mut i = start + 1;
    loop {
        if i >= text.len() {
            return Err(JsonError::End);
        }
        let u = text[i];
        if u == 0x22 {
            return Ok((out, i + 1));
        }
        if u < 0x20 {
            return Err(JsonError::Unexpected(i));
        }
        if u != 0x5C {
            out.push(u);
            i += 1;
            continue;
        }
        i += 1;
        if i >= text.len() {
            return Err(JsonError::End);
        }
        let e = text[i];
        let plain = match e {
            0x22 => 0x22,
            0x5C => 0x5C,
            0x2F => 0x2F,
            0x62 => 0x08,
            0x66 => 0x0C,
            0x6E => 0x0A,
            0x72 => 0x0D,
            0x74 => 0x09,
            _ => 0,
        };
        if plain != 0 {
            out.push(plain);
            i += 1;
        } else if e == 0x75 {
            let mut code: u16 = 0;
            let mut k = 1;
            while k <= 4 {
                if i + k >= text.len() {
                    return Err(JsonError::End);
                }
                match hex_digit(text[i + k]) {
                    Some(d) => code = code * 16 + d,
                    None => return Err(JsonError::Unexpected(i + k)),
                }
                k += 1;
            }
            out.push(code);
            i += 5;
        } else {
            return Err(JsonError::Unexpected(i));
        }
    }
}

/// The number that starts at `start` (a `-` or a digit): its value, and the index after it.
fn read_number(text: &[u16], start: usize) -> Result<(f64, usize), JsonError> {
    let digit = |i: usize| i < text.len() && text[i] >= 0x30 && text[i] <= 0x39;
    let mut i = start;
    if text[i] == 0x2D {
        i += 1;
    }
    if i >= text.len() {
        return Err(JsonError::End);
    }
    if text[i] == 0x30 {
        i += 1;
    } else if digit(i) {
        while digit(i) {
            i += 1;
        }
    } else {
        return Err(JsonError::Unexpected(i));
    }
    if i < text.len() && text[i] == 0x2E {
        i += 1;
        if i >= text.len() {
            return Err(JsonError::End);
        }
        if !digit(i) {
            return Err(JsonError::Unexpected(i));
        }
        while digit(i) {
            i += 1;
        }
    }
    if i < text.len() && (text[i] == 0x65 || text[i] == 0x45) {
        i += 1;
        if i < text.len() && (text[i] == 0x2B || text[i] == 0x2D) {
            i += 1;
        }
        if i >= text.len() {
            return Err(JsonError::End);
        }
        if !digit(i) {
            return Err(JsonError::Unexpected(i));
        }
        while digit(i) {
            i += 1;
        }
    }
    Ok((string_to_number(&text[start..i]), i))
}

/// A literal word (`true`, `false`, `null`) at `start`.
fn read_word(text: &[u16], start: usize, word: &str) -> Result<usize, JsonError> {
    let mut i = start;
    for c in word.bytes() {
        if i >= text.len() {
            return Err(JsonError::End);
        }
        if text[i] != c as u16 {
            return Err(JsonError::Unexpected(i));
        }
        i += 1;
    }
    Ok(i)
}

/// `JSON.parse(text)` without the reviver: the value, or where the text stops being JSON.
pub fn parse(text: &[u16]) -> Result<JsonValue, JsonError> {
    let mut stack: Vec<Open> = Vec::new();
    let mut i = skip_space(text, 0);
    loop {
        // The start of a value at `i`: either a whole value (a leaf, or an empty container), or an opening that starts
        // a container and goes round again for its first value.
        if i >= text.len() {
            return Err(JsonError::End);
        }
        let c = text[i];
        let mut value: Option<JsonValue> = None;
        if c == 0x7B {
            i = skip_space(text, i + 1);
            if i < text.len() && text[i] == 0x7D {
                value = Some(JsonValue::Object(Vec::new()));
                i += 1;
            } else {
                if stack.len() >= MAX_DEPTH {
                    return Err(JsonError::TooDeep);
                }
                if i >= text.len() {
                    return Err(JsonError::End);
                }
                if text[i] != 0x22 {
                    return Err(JsonError::Unexpected(i));
                }
                let (key, next) = read_string(text, i)?;
                i = skip_space(text, next);
                if i >= text.len() {
                    return Err(JsonError::End);
                }
                if text[i] != 0x3A {
                    return Err(JsonError::Unexpected(i));
                }
                i = skip_space(text, i + 1);
                stack.push(Open::Object(Vec::new(), key));
            }
        } else if c == 0x5B {
            i = skip_space(text, i + 1);
            if i < text.len() && text[i] == 0x5D {
                value = Some(JsonValue::Array(Vec::new()));
                i += 1;
            } else {
                if stack.len() >= MAX_DEPTH {
                    return Err(JsonError::TooDeep);
                }
                stack.push(Open::Array(Vec::new()));
            }
        } else if c == 0x22 {
            let (s, next) = read_string(text, i)?;
            value = Some(JsonValue::String(s));
            i = next;
        } else if c == 0x2D || (c >= 0x30 && c <= 0x39) {
            let (n, next) = read_number(text, i)?;
            value = Some(JsonValue::Number(n));
            i = next;
        } else if c == 0x74 {
            i = read_word(text, i, "true")?;
            value = Some(JsonValue::Bool(true));
        } else if c == 0x66 {
            i = read_word(text, i, "false")?;
            value = Some(JsonValue::Bool(false));
        } else if c == 0x6E {
            i = read_word(text, i, "null")?;
            value = Some(JsonValue::Null);
        } else {
            return Err(JsonError::Unexpected(i));
        }
        // A value is complete: give it to the container that is open, and close the containers that it ends.
        while let Some(done) = value.take() {
            let top = match stack.pop() {
                Some(t) => t,
                None => {
                    i = skip_space(text, i);
                    if i < text.len() {
                        return Err(JsonError::Unexpected(i));
                    }
                    return Ok(done);
                }
            };
            i = skip_space(text, i);
            if i >= text.len() {
                return Err(JsonError::End);
            }
            let d = text[i];
            match top {
                Open::Array(mut items) => {
                    items.push(done);
                    if d == 0x2C {
                        i = skip_space(text, i + 1);
                        stack.push(Open::Array(items));
                    } else if d == 0x5D {
                        i += 1;
                        value = Some(JsonValue::Array(items));
                    } else {
                        return Err(JsonError::Unexpected(i));
                    }
                }
                Open::Object(mut pairs, key) => {
                    pairs.push((key, done));
                    if d == 0x2C {
                        i = skip_space(text, i + 1);
                        if i >= text.len() {
                            return Err(JsonError::End);
                        }
                        if text[i] != 0x22 {
                            return Err(JsonError::Unexpected(i));
                        }
                        let (next_key, next) = read_string(text, i)?;
                        i = skip_space(text, next);
                        if i >= text.len() {
                            return Err(JsonError::End);
                        }
                        if text[i] != 0x3A {
                            return Err(JsonError::Unexpected(i));
                        }
                        i = skip_space(text, i + 1);
                        stack.push(Open::Object(pairs, next_key));
                    } else if d == 0x7D {
                        i += 1;
                        value = Some(JsonValue::Object(pairs));
                    } else {
                        return Err(JsonError::Unexpected(i));
                    }
                }
            }
        }
    }
}

/// The value of `key` as an array index (ECMA-262, 6.1.7: a canonical decimal number from 0 to 2^32 - 2), or `None`.
fn array_index(key: &[u16]) -> Option<u64> {
    if key.is_empty() || key.len() > 10 {
        return None;
    }
    if key[0] == 0x30 {
        return if key.len() == 1 { Some(0) } else { None };
    }
    let mut v: u64 = 0;
    for &u in key {
        if u < 0x30 || u > 0x39 {
            return None;
        }
        v = v * 10 + (u - 0x30) as u64;
    }
    if v <= 4294967294 {
        Some(v)
    } else {
        None
    }
}

/// The pairs of an object as a JavaScript object holds them: a key that is repeated once, with its last value at the
/// place of its first, and the keys that are array indices first, by value, then the others in the order they came.
pub fn properties(pairs: &[(Vec<u16>, JsonValue)]) -> Vec<(&[u16], &JsonValue)> {
    let mut place: HashMap<&[u16], usize> = HashMap::new();
    let mut unique: Vec<(&[u16], &JsonValue)> = Vec::new();
    for (key, value) in pairs {
        match place.get(key.as_slice()) {
            Some(&at) => unique[at].1 = value,
            None => {
                place.insert(key.as_slice(), unique.len());
                unique.push((key.as_slice(), value));
            }
        }
    }
    let mut indices: Vec<(u64, usize)> = Vec::new();
    let mut k = 0;
    while k < unique.len() {
        if let Some(n) = array_index(unique[k].0) {
            indices.push((n, k));
        }
        k += 1;
    }
    if indices.is_empty() {
        return unique;
    }
    indices.sort();
    let mut out: Vec<(&[u16], &JsonValue)> = Vec::with_capacity(unique.len());
    for (_, at) in &indices {
        out.push(unique[*at]);
    }
    let mut k = 0;
    while k < unique.len() {
        if array_index(unique[k].0).is_none() {
            out.push(unique[k]);
        }
        k += 1;
    }
    out
}
