// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT

//! `toFixed`, `toExponential` and `toPrecision` (ECMA-262, 21.1.3.3, 21.1.3.2 and 21.1.3.5): the digits of the exact
//! value of the float, rounded to the nearest, a tie to the larger. The exact value is `m * 2^e`, and the rounding is
//! done on integers with `BigInt`: the language's tie rule is not Rust's (which rounds a tie to the even digit), and a
//! tie is not rare, since 0.5, 2.5 and 1.125 are exact.

use crate::bigint::{f64_parts, BigInt};
use std::cmp::Ordering;
use super::print::to_string;
use super::shortest::{big, pow10, shortest_digits};

/// The integer nearest to `m * 2^e * 10^k` (m is not negative), the larger one at a tie.
fn scaled(m: u64, e: i32, k: i32) -> BigInt {
    let mut num = big(m);
    let mut den = big(1);
    if e > 0 {
        num = num.shl(&big(e as u64)).unwrap_or_else(|_| BigInt::zero());
    } else if e < 0 {
        den = den.shl(&big((-e) as u64)).unwrap_or_else(|_| BigInt::zero());
    }
    if k > 0 {
        num = num.mul(&pow10(k as u32)).unwrap_or_else(|_| BigInt::zero());
    } else if k < 0 {
        den = den.mul(&pow10((-k) as u32)).unwrap_or_else(|_| BigInt::zero());
    }
    // floor((2 num + den) / (2 den))
    let two_num = num.shl(&big(1)).unwrap_or_else(|_| BigInt::zero());
    let two_den = den.shl(&big(1)).unwrap_or_else(|_| BigInt::zero());
    two_num
        .add(&den)
        .and_then(|top| top.div(&two_den))
        .unwrap_or_else(|_| BigInt::zero())
}

/// `m * 2^e` compared with `10^g`, exactly.
fn compare_pow10(m: u64, e: i32, g: i32) -> Ordering {
    let mut left = big(m);
    let mut right = big(1);
    if e > 0 {
        left = left.shl(&big(e as u64)).unwrap_or_else(|_| BigInt::zero());
    } else if e < 0 {
        right = right.shl(&big((-e) as u64)).unwrap_or_else(|_| BigInt::zero());
    }
    if g > 0 {
        right = right.mul(&pow10(g as u32)).unwrap_or_else(|_| BigInt::zero());
    } else if g < 0 {
        left = left.mul(&pow10((-g) as u32)).unwrap_or_else(|_| BigInt::zero());
    }
    left.cmp(&right)
}

/// The `count` significant digits of `x` (positive, finite, not zero), rounded, and the exponent of the first.
fn round_to_digits(x: f64, count: usize) -> (String, i32) {
    let (_, m, e) = f64_parts(x).unwrap_or((false, 0, 0));
    // The exponent of the shortest form is a first guess (1e-6 is the shortest form of a float that is a little less,
    // and its first digit is a 9 one place lower): made exact against the powers of ten.
    let (_, point) = shortest_digits(x);
    let mut exponent = point - 1;
    while compare_pow10(m, e, exponent) == Ordering::Less {
        exponent -= 1;
    }
    while compare_pow10(m, e, exponent + 1) != Ordering::Less {
        exponent += 1;
    }
    // Rounding up (9.99 to 10.0) still makes the digits one too many: the length says so.
    loop {
        let n = scaled(m, e, count as i32 - 1 - exponent);
        let digits = n.to_string_radix(10);
        if digits.len() < count {
            exponent -= 1;
        } else if digits.len() > count {
            exponent += 1;
        } else {
            return (digits, exponent);
        }
    }
}

/// `x.toFixed(f)`, for `f` from 0 to 100 (the caller checks it).
pub fn to_fixed(x: f64, f: usize) -> String {
    if x.is_nan() || x >= 1e21 || x <= -1e21 {
        return to_string(x);
    }
    let negative = x < 0.0;
    let a = if negative { -x } else { x };
    let (_, m, e) = f64_parts(a).unwrap_or((false, 0, 0));
    let mut digits = scaled(m, e, f as i32).to_string_radix(10);
    let mut out = String::new();
    if negative {
        out.push('-');
    }
    if f == 0 {
        out.push_str(&digits);
        return out;
    }
    while digits.len() <= f {
        digits.insert(0, '0');
    }
    let split = digits.len() - f;
    out.push_str(&digits[..split]);
    out.push('.');
    out.push_str(&digits[split..]);
    out
}

fn exponent_text(e: i32) -> String {
    format!("e{}{}", if e < 0 { '-' } else { '+' }, e.abs())
}

/// `x.toExponential(f)` with `f` from 0 to 100 (the caller checks it); `None` as many digits as it takes.
pub fn to_exponential(x: f64, f: Option<usize>) -> String {
    if x.is_nan() || x == f64::INFINITY || x == f64::NEG_INFINITY {
        return to_string(x);
    }
    let negative = x < 0.0;
    let a = if negative { -x } else { x };
    let mut out = String::new();
    if negative {
        out.push('-');
    }
    let (digits, exponent) = if a == 0.0 {
        ("0".repeat(f.unwrap_or(0) + 1), 0)
    } else {
        match f {
            None => {
                let (digits, point) = shortest_digits(a);
                (digits, point - 1)
            }
            Some(f) => round_to_digits(a, f + 1),
        }
    };
    out.push_str(&digits[..1]);
    if digits.len() > 1 {
        out.push('.');
        out.push_str(&digits[1..]);
    }
    out.push_str(&exponent_text(exponent));
    out
}

/// `x.toPrecision(p)` with `p` from 1 to 100.
///
/// # Panics
/// If `x` is finite and `p` is not from 1 to 100 (the language throws a `RangeError`: the caller checks it).
pub fn to_precision(x: f64, p: usize) -> String {
    if x.is_nan() || x == f64::INFINITY || x == f64::NEG_INFINITY {
        return to_string(x);
    }
    assert!((1..=100).contains(&p), "precision must be from 1 to 100");
    let negative = x < 0.0;
    let a = if negative { -x } else { x };
    let mut out = String::new();
    if negative {
        out.push('-');
    }
    let (digits, e) = if a == 0.0 { ("0".repeat(p), 0) } else { round_to_digits(a, p) };
    if e < -6 || e >= p as i32 {
        out.push_str(&digits[..1]);
        if p > 1 {
            out.push('.');
            out.push_str(&digits[1..]);
        }
        out.push_str(&exponent_text(e));
    } else if e == p as i32 - 1 {
        out.push_str(&digits);
    } else if e >= 0 {
        out.push_str(&digits[..(e + 1) as usize]);
        out.push('.');
        out.push_str(&digits[(e + 1) as usize..]);
    } else {
        out.push_str("0.");
        out.push_str(&"0".repeat((-(e + 1)) as usize));
        out.push_str(&digits);
    }
    out
}
