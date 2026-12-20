// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT AND BSD-3-Clause AND SunPro
//
// `atanh` follows fdlibm's e_atanh.c (Copyright Sun Microsystems: see LICENSE-FDLIBM).
// `hypot` follows V8's `MathHypot` (src/builtins/math.tq, BSD-3-Clause, Copyright the V8 project authors): the language
// leaves the arithmetic of the sum to the engine, and V8's scales by the largest value and adds with Kahan's
// compensation, which is what the pages that run in Node and Chrome see. The rest is the specification's text.

//! `Math`: the functions of ECMA-262, 21.3.2, as pure functions on `f64`.
//!
//! What the language fixes to the bit is exact here, and checked against Node (338,247 cases of three seeds, `tools/compare_math.py`): `round`, `sign`,
//! `trunc`, `fround`, `f16round`, `clz32`, `imul`, `max`, `min`, `hypot` and the special cases of `pow`. The elementary
//! functions (`sin`, `exp`, `log` and the others) are the language's "implementation-approximated": each is the
//! platform's own (Rust's `f64` methods, which call the C library's), whose last bit may differ from V8's, which has its
//! own port of fdlibm. `tools/compare_math.py` counts how often, and by how many units in the last place, and checks that the special values (NaN, the infinities, the zeros and their
//! signs, the edges of each domain) are the same. Nothing here reads a clock or a random number: there is no `Math.random`.

#[doc(hidden)]
pub mod check;
mod half;

use super::number::{to_int32, to_uint32};

pub use half::f16round;

pub fn abs(x: f64) -> f64 {
    x.abs()
}
pub fn acos(x: f64) -> f64 {
    x.acos()
}
pub fn acosh(x: f64) -> f64 {
    x.acosh()
}
pub fn asin(x: f64) -> f64 {
    x.asin()
}
pub fn asinh(x: f64) -> f64 {
    x.asinh()
}
pub fn atan(x: f64) -> f64 {
    x.atan()
}
/// `atanh` as fdlibm's e_atanh.c computes it (see LICENSE-FDLIBM; V8 ports it): on the absolute value, with the sign put back at the end.
/// Rust's `f64::atanh` runs `ln_1p` on the signed value, and for an `x` near -1 that is a catastrophic cancellation:
/// `atanh(-0.9999999999999999)` came out 10^14 units in the last place away from V8's answer.
pub fn atanh(x: f64) -> f64 {
    if x.is_nan() || x.abs() > 1.0 {
        return f64::NAN;
    }
    if x.abs() == 1.0 {
        return x * f64::INFINITY;
    }
    let a = x.abs();
    if a < 1.0 / ((1u64 << 28) as f64) {
        return x;
    }
    let t = if a < 0.5 {
        let t = a + a;
        0.5 * (t + t * a / (1.0 - a)).ln_1p()
    } else {
        0.5 * ((a + a) / (1.0 - a)).ln_1p()
    };
    if x.is_sign_negative() {
        -t
    } else {
        t
    }
}
pub fn atan2(y: f64, x: f64) -> f64 {
    y.atan2(x)
}
pub fn cbrt(x: f64) -> f64 {
    x.cbrt()
}
pub fn ceil(x: f64) -> f64 {
    x.ceil()
}
pub fn cos(x: f64) -> f64 {
    x.cos()
}
pub fn cosh(x: f64) -> f64 {
    x.cosh()
}
pub fn exp(x: f64) -> f64 {
    x.exp()
}
pub fn expm1(x: f64) -> f64 {
    x.exp_m1()
}
pub fn floor(x: f64) -> f64 {
    x.floor()
}
pub fn log(x: f64) -> f64 {
    x.ln()
}
pub fn log1p(x: f64) -> f64 {
    x.ln_1p()
}
pub fn log10(x: f64) -> f64 {
    x.log10()
}
pub fn log2(x: f64) -> f64 {
    x.log2()
}
pub fn sin(x: f64) -> f64 {
    x.sin()
}
pub fn sinh(x: f64) -> f64 {
    x.sinh()
}
pub fn sqrt(x: f64) -> f64 {
    x.sqrt()
}
pub fn tan(x: f64) -> f64 {
    x.tan()
}
pub fn tanh(x: f64) -> f64 {
    x.tanh()
}
pub fn trunc(x: f64) -> f64 {
    x.trunc()
}

/// `Math.fround`: the nearest float of 32 bits, ties to even.
pub fn fround(x: f64) -> f64 {
    (x as f32) as f64
}

/// `Math.clz32`: the leading zero bits of `ToUint32(x)`.
pub fn clz32(x: f64) -> f64 {
    to_uint32(x).leading_zeros() as f64
}

/// `Math.imul`: the product of the `ToInt32` of both, modulo 2^32, as a signed 32-bit number.
pub fn imul(a: f64, b: f64) -> f64 {
    to_int32(a).wrapping_mul(to_int32(b)) as f64
}

/// `Math.sign`.
pub fn sign(x: f64) -> f64 {
    if x.is_nan() || x == 0.0 {
        x
    } else if x > 0.0 {
        1.0
    } else {
        -1.0
    }
}

/// `Math.round`: the nearest integer, and the one nearer to +Infinity at a tie (-0.5 gives -0, 2.5 gives 3, -2.5 gives
/// -2). `floor(x + 0.5)` is wrong for 0.49999999999999994, where the sum rounds to 1.
pub fn round(x: f64) -> f64 {
    if x.is_nan() || x.is_infinite() || x.abs() >= 4503599627370496.0 {
        return x;
    }
    let f = x.floor();
    let r = if x - f >= 0.5 { f + 1.0 } else { f };
    if r == 0.0 && (x < 0.0 || (x == 0.0 && x.is_sign_negative())) {
        -0.0
    } else {
        r
    }
}

/// `Math.pow` (`Number::exponentiate`): C's `pow`, except where the two differ. `pow(1, NaN)` is 1 in C and NaN here, and
/// `pow(1, Infinity)` and `pow(-1, Infinity)` are 1 in C and NaN here.
pub fn pow(x: f64, y: f64) -> f64 {
    if y.is_nan() {
        return f64::NAN;
    }
    if y == 0.0 {
        return 1.0;
    }
    if (x == 1.0 || x == -1.0) && y.is_infinite() {
        return f64::NAN;
    }
    x.powf(y)
}

/// Whether `v` is a zero with its sign bit set.
fn is_negative_zero(v: f64) -> bool {
    v == 0.0 && v.is_sign_negative()
}

/// `Math.max(...values)`: NaN if any is, and +0 is larger than -0.
pub fn max(values: &[f64]) -> f64 {
    let mut result = f64::NEG_INFINITY;
    let mut nan = false;
    for &v in values {
        if v.is_nan() {
            nan = true;
        } else if v > result || (v == 0.0 && result == 0.0 && is_negative_zero(result)) {
            result = v;
        }
    }
    if nan {
        f64::NAN
    } else {
        result
    }
}

/// `Math.min(...values)`: NaN if any is, and -0 is smaller than +0.
pub fn min(values: &[f64]) -> f64 {
    let mut result = f64::INFINITY;
    let mut nan = false;
    for &v in values {
        if v.is_nan() {
            nan = true;
        } else if v < result || (v == 0.0 && result == 0.0 && is_negative_zero(v)) {
            result = v;
        }
    }
    if nan {
        f64::NAN
    } else {
        result
    }
}

/// `Math.hypot(...values)`: an infinity wins over a NaN, a NaN over the rest, and no values or only zeros give +0.
pub fn hypot(values: &[f64]) -> f64 {
    let mut largest = 0.0f64;
    let mut nan = false;
    for &v in values {
        let a = v.abs();
        if a == f64::INFINITY {
            return f64::INFINITY;
        }
        if a.is_nan() {
            nan = true;
        } else if a > largest {
            largest = a;
        }
    }
    if nan {
        return f64::NAN;
    }
    if largest == 0.0 {
        return 0.0;
    }
    // The squares of the values scaled by the largest, added with Kahan's compensation: the scale keeps the squares
    // from overflowing or vanishing, and the compensation keeps the rounding of the sum from growing with its length.
    let mut sum = 0.0f64;
    let mut compensation = 0.0f64;
    for &v in values {
        let n = v.abs() / largest;
        let summand = n * n - compensation;
        let preliminary = sum + summand;
        compensation = (preliminary - sum) - summand;
        sum = preliminary;
    }
    sum.sqrt() * largest
}
