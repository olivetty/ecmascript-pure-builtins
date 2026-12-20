// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT
//
// `parse_float` and `parse_int` follow Lumen's (lucid-softworks/lumen, crates/lumen/src/builtins/globals.rs, MIT,
// Copyright (c) 2026 Lucid Softworks limited; LICENSE-LUMEN), with the digits made exact by `BigInt`.

//! `StringToNumber` (`Number("...")`, `+"..."`), `parseFloat` and `parseInt` (ECMA-262, 7.1.4.1, 19.2.4 and 19.2.5), on
//! UTF-16 units.

use crate::bigint::BigInt;
use crate::jstr::is_space_unit;

/// More digits than this are a number past the largest float, in every radix: 1,025 binary digits are 2^1024.
const MOST_DIGITS: usize = 1100;

fn trim_start(text: &[u16]) -> &[u16] {
    let mut a = 0;
    while a < text.len() && is_space_unit(text[a]) {
        a += 1;
    }
    &text[a..]
}

/// The units as ASCII, or `None` if any is not.
fn ascii(text: &[u16]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len());
    for &u in text {
        if u >= 128 {
            return None;
        }
        out.push(u as u8);
    }
    Some(out)
}

/// The length of the longest prefix of `b` that is a `StrUnsignedDecimalLiteral` without `Infinity`: digits, a point and
/// digits (one digit at least), then an exponent that has digits. 0 if there is none.
fn decimal_prefix(b: &[u8]) -> usize {
    let mut i = 0;
    let mut digits = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
        digits += 1;
    }
    if i < b.len() && b[i] == b'.' {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
            digits += 1;
        }
    }
    if digits == 0 {
        return 0;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut j = i + 1;
        if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
            j += 1;
        }
        let start = j;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
        if j > start {
            i = j;
        }
    }
    i
}

/// The decimal text `b` (a sign, if any, and a literal that `decimal_prefix` accepted whole) as a float, the nearest.
fn decimal_value(b: &[u8]) -> f64 {
    match std::str::from_utf8(b) {
        Ok(text) => text.parse::<f64>().unwrap_or(f64::NAN),
        Err(_) => f64::NAN,
    }
}

/// `StringToNumber(text)`: the text without its spaces is a decimal, `Infinity`, or `0x`, `0o` or `0b` and digits; the
/// empty text is 0; anything else is NaN.
pub fn string_to_number(text: &[u16]) -> f64 {
    let mut a = 0;
    let mut e = text.len();
    while a < e && is_space_unit(text[a]) {
        a += 1;
    }
    while e > a && is_space_unit(text[e - 1]) {
        e -= 1;
    }
    let t = &text[a..e];
    if t.is_empty() {
        return 0.0;
    }
    let b = match ascii(t) {
        Some(b) => b,
        None => return f64::NAN,
    };
    if b.len() >= 2 && b[0] == b'0' {
        let radix = match b[1] {
            b'x' | b'X' => 16,
            b'o' | b'O' => 8,
            b'b' | b'B' => 2,
            _ => 0,
        };
        if radix != 0 {
            return match BigInt::parse_digits(&b[2..], radix) {
                Ok(Some(v)) => v.to_f64(),
                Ok(None) => f64::NAN,
                // More than a million bits: past the largest float.
                Err(_) => f64::INFINITY,
            };
        }
    }
    let (negative, body) = match b[0] {
        b'-' => (true, &b[1..]),
        b'+' => (false, &b[1..]),
        _ => (false, &b[..]),
    };
    if body == b"Infinity" {
        return if negative { f64::NEG_INFINITY } else { f64::INFINITY };
    }
    if decimal_prefix(body) != body.len() {
        return f64::NAN;
    }
    decimal_value(&b)
}

/// `parseFloat(text)`: the longest prefix, after the spaces, that is a decimal or `Infinity`; NaN if there is none.
pub fn parse_float(text: &[u16]) -> f64 {
    let t = trim_start(text);
    // Only the first characters can be part of a number: the rest is dropped as soon as it is not ASCII.
    let mut b = Vec::with_capacity(t.len().min(4096));
    for &u in t {
        if u >= 128 {
            break;
        }
        b.push(u as u8);
    }
    let (negative, sign_len) = match b.first() {
        Some(b'-') => (true, 1),
        Some(b'+') => (false, 1),
        _ => (false, 0),
    };
    let body = &b[sign_len..];
    if body.starts_with(b"Infinity") {
        return if negative { f64::NEG_INFINITY } else { f64::INFINITY };
    }
    let n = decimal_prefix(body);
    if n == 0 {
        return f64::NAN;
    }
    decimal_value(&b[..sign_len + n])
}

/// The value of `digits` (all of them digits of `radix`) as V8 computes it for a radix that is neither 10 nor a power of
/// two: the language lets the engine approximate there ("mathInt may be an implementation-approximated integer value").
/// The digits are taken in parts that fit in 32 bits, and each part is added to the number so far in a float, so a
/// number of more than 53 bits is not the nearest float. Node does it in this way, and the pages that run in it see it.
fn approximate(digits: &[u8], radix: u32) -> f64 {
    let mut number = 0.0f64;
    let mut i = 0;
    while i < digits.len() {
        let mut part: u32 = 0;
        let mut multiplier: u32 = 1;
        while i < digits.len() {
            let m = multiplier * radix;
            if m > 0xFFFF_FFFF / 36 {
                break;
            }
            let d = (digits[i] as char).to_digit(radix).unwrap_or(0);
            part = part * radix + d;
            multiplier = m;
            i += 1;
        }
        number = number * multiplier as f64 + part as f64;
    }
    number
}

/// `parseInt(text, radix)`, with the radix already converted by `ToInt32`: 0 stands for none.
pub fn parse_int(text: &[u16], radix: i32) -> f64 {
    let t = trim_start(text);
    let mut i = 0;
    let negative = match t.first() {
        Some(45) => {
            i = 1;
            true
        }
        Some(43) => {
            i = 1;
            false
        }
        _ => false,
    };
    let mut r = radix;
    let mut strip = true;
    if r != 0 {
        if r < 2 || r > 36 {
            return f64::NAN;
        }
        if r != 16 {
            strip = false;
        }
    } else {
        r = 10;
    }
    if strip && i + 1 < t.len() && t[i] == 48 && (t[i + 1] == 120 || t[i + 1] == 88) {
        i += 2;
        r = 16;
    }
    let mut digits: Vec<u8> = Vec::new();
    while i < t.len() && t[i] < 128 && (t[i] as u8 as char).to_digit(r as u32).is_some() {
        digits.push(t[i] as u8);
        i += 1;
    }
    if digits.is_empty() {
        return f64::NAN;
    }
    let first = digits.iter().position(|&d| d != b'0').unwrap_or(digits.len());
    let digits = &digits[first..];
    let value = if digits.is_empty() {
        0.0
    } else if digits.len() > MOST_DIGITS {
        f64::INFINITY
    } else if r != 10 && r & (r - 1) != 0 {
        approximate(digits, r as u32)
    } else {
        match BigInt::parse_digits(digits, r as u32) {
            Ok(Some(v)) => v.to_f64(),
            _ => f64::INFINITY,
        }
    };
    if negative {
        -value
    } else {
        value
    }
}
