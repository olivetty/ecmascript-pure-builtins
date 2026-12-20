// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT AND BSD-3-Clause
//
// The radix printer follows V8's `DoubleToRadixStringView` (src/numbers/conversions.cc, BSD-3-Clause, Copyright the V8
// project authors), which the language leaves to the engine ("an implementation-approximated string"); the layout of
// the decimal one is the specification's `Number::toString` (ECMA-262, 6.1.6.1.20). Lumen's `format_number`
// (lucid-softworks/lumen, MIT) laid the decimal one out the same way.

//! `Number::toString`.

use super::shortest::shortest_digits;

/// `Number::toString(x)` in base 10.
pub fn to_string(x: f64) -> String {
    if x.is_nan() {
        return "NaN".to_string();
    }
    if x == 0.0 {
        return "0".to_string();
    }
    if x < 0.0 {
        return format!("-{}", to_string(-x));
    }
    if x == f64::INFINITY {
        return "Infinity".to_string();
    }
    let (digits, n) = shortest_digits(x);
    let k = digits.len() as i32;
    if k <= n && n <= 21 {
        // An integer: the digits and zeros.
        format!("{}{}", digits, "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        format!("{}.{}", &digits[..n as usize], &digits[n as usize..])
    } else if -6 < n && n <= 0 {
        format!("0.{}{}", "0".repeat((-n) as usize), digits)
    } else {
        let e = n - 1;
        let sign = if e < 0 { '-' } else { '+' };
        if k == 1 {
            format!("{}e{}{}", digits, sign, e.abs())
        } else {
            format!("{}.{}e{}{}", &digits[..1], &digits[1..], sign, e.abs())
        }
    }
}

fn digit_char(d: u32) -> char {
    char::from_digit(d, 36).unwrap_or('0')
}

/// `x.toString(radix)` for a radix from 2 to 36: the digits of the integer part, then those of the fraction as far as
/// the float's own precision goes.
///
/// # Panics
/// If `radix` is not from 2 to 36 (the language throws a `RangeError`: the caller checks it).
pub fn to_string_radix(x: f64, radix: u32) -> String {
    if radix == 10 || x.is_nan() || x == 0.0 || x == f64::INFINITY || x == f64::NEG_INFINITY {
        return to_string(x);
    }
    assert!((2..=36).contains(&radix), "radix must be from 2 to 36");
    let negative = x < 0.0;
    let value = if negative { -x } else { x };
    let r = radix as f64;
    let mut integer = value.floor();
    let mut fraction = value - integer;
    // Fractional digits only up to the float's precision: half the distance to the next float.
    let mut delta = 0.5 * (f64::from_bits(value.to_bits() + 1) - value);
    let smallest = f64::from_bits(1);
    if delta < smallest {
        delta = smallest;
    }
    let mut frac_digits: Vec<u32> = Vec::new();
    if fraction >= delta {
        loop {
            fraction *= r;
            delta *= r;
            let digit = fraction as u32;
            frac_digits.push(digit);
            fraction -= digit as f64;
            // Round to even; a carry goes back through the digits that are written.
            if (fraction > 0.5 || (fraction == 0.5 && digit & 1 == 1)) && fraction + delta > 1.0 {
                loop {
                    match frac_digits.pop() {
                        None => {
                            integer += 1.0;
                            break;
                        }
                        Some(d) => {
                            if d + 1 < radix {
                                frac_digits.push(d + 1);
                                break;
                            }
                        }
                    }
                }
                break;
            }
            if fraction < delta {
                break;
            }
        }
    }
    // The integer part, least significant digit first. A digit that the float cannot tell (its place is below the
    // float's last bit) is written as 0.
    let mut int_digits: Vec<u32> = Vec::new();
    while integer / r >= 9007199254740992.0 {
        integer /= r;
        int_digits.push(0);
    }
    loop {
        // After the divisions above `integer` is not a whole number, and its remainder keeps the fraction, as V8's
        // `Modulo` does: the digit is the whole part of it.
        let rem = integer % r;
        int_digits.push(rem as u32);
        integer = (integer - rem) / r;
        if integer <= 0.0 {
            break;
        }
    }
    let mut out = String::new();
    if negative {
        out.push('-');
    }
    for d in int_digits.iter().rev() {
        out.push(digit_char(*d));
    }
    if !frac_digits.is_empty() {
        out.push('.');
        for d in &frac_digits {
            out.push(digit_char(*d));
        }
    }
    out
}
