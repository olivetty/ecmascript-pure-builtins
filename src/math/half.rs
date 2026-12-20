// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT

//! `Math.f16round`: the nearest float of 16 bits (1 sign bit, 5 of exponent, 10 of significand), ties to even, as a
//! float of 64 bits. Done on the value and not through a type of 16 bits: every step is exact.

/// 2^k for a `k` from -24 to 5 (the quantum of a half-precision number from the subnormals up to the largest).
fn power_of_two(k: i32) -> f64 {
    f64::from_bits(((k + 1023) as u64) << 52)
}

pub fn f16round(x: f64) -> f64 {
    if x.is_nan() || x == 0.0 || x.is_infinite() {
        return x;
    }
    let negative = x < 0.0;
    let a = x.abs();
    // 65520 is halfway from the largest half-precision number (65504) to the next power of two, which would be even
    // but has no place: it rounds up to Infinity. 2^-25 is halfway from 0 to the smallest subnormal: it rounds to 0.
    let magnitude = if a >= 65520.0 {
        f64::INFINITY
    } else if a <= 2.9802322387695312e-8 {
        0.0
    } else {
        // The exponent of `a` (it is a normal number here), and the quantum of its place: 10 bits below its first.
        let exponent = ((a.to_bits() >> 52) & 0x7FF) as i32 - 1023;
        let quantum = power_of_two(if exponent < -14 { -24 } else { exponent - 10 });
        let m = a / quantum;
        let f = m.floor();
        let d = m - f;
        let r = if d > 0.5 || (d == 0.5 && f % 2.0 == 1.0) { f + 1.0 } else { f };
        r * quantum
    };
    if negative {
        -magnitude
    } else {
        magnitude
    }
}
