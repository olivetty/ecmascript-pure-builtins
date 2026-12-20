// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT

//! The shortest decimal digits of a float, as ECMA-262's `Number::toString` wants them.

use crate::bigint::{f64_parts, BigInt};

pub(crate) fn big(n: u64) -> BigInt {
    BigInt::from_u64(n)
}

/// 10^k as a BigInt.
pub(crate) fn pow10(k: u32) -> BigInt {
    big(10).pow(&big(k as u64)).unwrap_or_else(|_| BigInt::zero())
}

/// The shortest decimal digits that read back as `x` (positive and finite, not zero), and the place of the point: the
/// value is `0.DIGITS * 10^point`, so `1.5` is `("15", 1)` and `0.001` is `("1", -2)`. Where two numbers of that length
/// are the same distance from `x` the even one is taken, as the language says (Rust's `{:e}` takes the larger).
pub(crate) fn shortest_digits(x: f64) -> (String, i32) {
    // Rust writes `d.ddde-5` or `de5`: the digits of the shortest form, then the exponent of the first one.
    let text = format!("{:e}", x);
    let (mantissa, exponent) = match text.split_once('e') {
        Some(parts) => parts,
        None => (text.as_str(), "0"),
    };
    let exp: i32 = exponent.parse().unwrap_or(0);
    let mut digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    while digits.len() > 1 && digits.ends_with('0') {
        digits.pop();
    }
    even_at_tie(x, digits, exp + 1)
}

/// If `x` lies exactly halfway between the integer `digits` and its neighbour (at the place of the last digit), and
/// `digits` is odd, the neighbour that is even, when it reads back as `x` too.
fn even_at_tie(x: f64, digits: String, point: i32) -> (String, i32) {
    let (_, m, e) = match f64_parts(x) {
        Some(parts) => parts,
        None => return (digits, point),
    };
    let last = match digits.as_bytes().last() {
        Some(c) => *c,
        None => return (digits, point),
    };
    if (last - b'0') % 2 == 0 {
        return (digits, point);
    }
    // x * 10^(k - point) as the fraction num / den.
    let s = digits.len() as i32 - point;
    let mut num = big(m);
    let mut den = big(1);
    if e > 0 {
        num = num.shl(&big(e as u64)).unwrap_or_else(|_| BigInt::zero());
    } else if e < 0 {
        den = den.shl(&big((-e) as u64)).unwrap_or_else(|_| BigInt::zero());
    }
    if s > 0 {
        num = num.mul(&pow10(s as u32)).unwrap_or_else(|_| BigInt::zero());
    } else if s < 0 {
        den = den.mul(&pow10((-s) as u32)).unwrap_or_else(|_| BigInt::zero());
    }
    // A tie when 2 * num / den is an odd integer.
    let two_num = num.shl(&big(1)).unwrap_or_else(|_| BigInt::zero());
    let q = two_num.div(&den).unwrap_or_else(|_| BigInt::zero());
    let r = two_num.rem(&den).unwrap_or_else(|_| BigInt::zero());
    if !r.is_zero() || !q.is_odd() {
        return (digits, point);
    }
    let low = q.sub(&big(1)).and_then(|v| v.shr(&big(1))).unwrap_or_else(|_| BigInt::zero());
    let mine = match BigInt::parse_digits(digits.as_bytes(), 10) {
        Ok(Some(v)) => v,
        _ => return (digits, point),
    };
    // `digits` is odd, so it is not the even one: the other is the neighbour on the other side.
    let other = if mine == low { low.add(&big(1)) } else { low.add(&big(0)) };
    let other = match other {
        Ok(v) => v,
        Err(_) => return (digits, point),
    };
    let mut text = other.to_string_radix(10);
    let mut new_point = point;
    if text.len() > digits.len() {
        new_point += 1;
    }
    while text.len() > 1 && text.ends_with('0') {
        text.pop();
    }
    let back = format!("0.{}e{}", text, new_point).parse::<f64>();
    match back {
        Ok(v) if v == x => (text, new_point),
        _ => (digits, point),
    }
}
