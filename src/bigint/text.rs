// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT
//
// Adapted from lucid-softworks/lumen, crates/lumen/src/bigint.rs at 8d5c43b5353e (MIT, Copyright (c) 2026 Lucid
// Softworks limited; the licence is LICENSE-LUMEN). Lumen divided the whole number once for each digit
// and multiplied it once for each digit; here a limb takes a chunk of digits at a time. Changes are listed in
// CHANGES.md.

//! BigInt and text: `toString(radix)`, the digits of a literal, and the `StringToBigInt` of the language.

use super::*;
use crate::jstr::is_space_unit;

/// The largest power of `radix` that a limb holds, and its exponent.
fn chunk_of(radix: u32) -> (u64, usize) {
    let mut power = radix as u64;
    let mut k = 1;
    while (power as u128) * (radix as u128) <= u64::MAX as u128 {
        power *= radix as u64;
        k += 1;
    }
    (power, k)
}

fn digit_char(d: u32) -> char {
    char::from_digit(d, 36).unwrap_or('0')
}

impl BigInt {
    /// The digits in `radix` (2 to 36), lower case, with a minus sign for a negative number.
    ///
    /// # Panics
    /// If `radix` is not from 2 to 36.
    pub fn to_string_radix(&self, radix: u32) -> String {
        assert!((2..=36).contains(&radix), "radix must be from 2 to 36");
        if self.is_zero() {
            return "0".to_string();
        }
        let (chunk, k) = chunk_of(radix);
        let mut parts: Vec<u64> = Vec::new();
        let mut cur = self.mag.clone();
        while !cur.is_empty() {
            let (q, r) = mag::divmod_small(&cur, chunk);
            parts.push(r);
            cur = q;
        }
        let mut out = String::new();
        if self.neg {
            out.push('-');
        }
        let mut i = parts.len();
        while i > 0 {
            i -= 1;
            let mut digits = Vec::new();
            let mut v = parts[i];
            while v > 0 {
                digits.push(digit_char((v % radix as u64) as u32));
                v /= radix as u64;
            }
            // Every part but the first (the most significant) is written with all its `k` digits.
            if i + 1 != parts.len() {
                while digits.len() < k {
                    digits.push('0');
                }
            }
            digits.reverse();
            out.extend(digits);
        }
        out
    }

    /// The number written with the digits `digits` (ASCII) in `radix`, with no sign; `None` if one is not a digit of
    /// that base, or there is none. `TooBig` if the value would have more than `MAX_BITS` bits.
    ///
    /// # Panics
    /// If `radix` is not from 2 to 36.
    pub fn parse_digits(digits: &[u8], radix: u32) -> Result<Option<BigInt>, BigError> {
        assert!((2..=36).contains(&radix), "radix must be from 2 to 36");
        if digits.is_empty() {
            return Ok(None);
        }
        let mut values = Vec::with_capacity(digits.len());
        for &c in digits {
            match (c as char).to_digit(radix) {
                Some(d) => values.push(d as u64),
                None => return Ok(None),
            }
        }
        // Skip the zeros in front: a long run of them costs nothing.
        let first = values.iter().position(|&d| d != 0).unwrap_or(values.len());
        let values = &values[first..];
        // A bound on the bits before computing any: log2(radix) is at most 5.17, so 6 bits a digit is safe, and 2^20
        // bits are not worth the exactness of a tighter one.
        if values.len() > MAX_BITS {
            return Err(BigError::TooBig);
        }
        let (chunk, k) = chunk_of(radix);
        let mut mag: Vec<u64> = Vec::new();
        let mut i = 0;
        while i < values.len() {
            let end = (i + k).min(values.len());
            let mut acc = 0u64;
            let mut scale = 1u64;
            for &d in &values[i..end] {
                acc = acc * radix as u64 + d;
                scale = scale.wrapping_mul(radix as u64);
            }
            // The last chunk may be short, and then its scale is radix^(its length), not the chunk.
            let m = if end - i == k { chunk } else { scale };
            mag::mul_small_add(&mut mag, m, acc);
            i = end;
        }
        BigInt::make(false, mag).checked().map(Some)
    }

    /// `StringToBigInt`: the text trimmed of spaces, then an integer in decimal (with a sign) or with the prefix `0x`,
    /// `0o` or `0b` (without one); empty text is 0n. `Ok(None)` if the text is not an integer (a `SyntaxError`).
    pub fn parse_units(text: &[u16]) -> Result<Option<BigInt>, BigError> {
        let mut a = 0;
        let mut b = text.len();
        while a < b && is_space_unit(text[a]) {
            a += 1;
        }
        while b > a && is_space_unit(text[b - 1]) {
            b -= 1;
        }
        let t = &text[a..b];
        if t.is_empty() {
            return Ok(Some(BigInt::zero()));
        }
        // Anything but ASCII is not a digit.
        let mut ascii = Vec::with_capacity(t.len());
        for &u in t {
            if u >= 128 {
                return Ok(None);
            }
            ascii.push(u as u8);
        }
        if ascii.len() > 2 && ascii[0] == b'0' {
            let radix = match ascii[1] {
                b'x' | b'X' => 16,
                b'o' | b'O' => 8,
                b'b' | b'B' => 2,
                _ => 0,
            };
            if radix != 0 {
                return BigInt::parse_digits(&ascii[2..], radix);
            }
        }
        let (neg, digits) = match ascii[0] {
            b'-' => (true, &ascii[1..]),
            b'+' => (false, &ascii[1..]),
            _ => (false, &ascii[..]),
        };
        match BigInt::parse_digits(digits, 10)? {
            Some(v) => Ok(Some(if neg { v.neg() } else { v })),
            None => Ok(None),
        }
    }
}
