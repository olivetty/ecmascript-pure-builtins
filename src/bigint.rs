// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT

#![allow(clippy::should_implement_trait)] // the methods are named as the language names its operations, and some answer with an error, which an operator cannot

//! BigInt: the number itself, adapted from Lumen's `bigint.rs` (lucid-softworks/lumen, MIT) and cut by concern: the
//! magnitudes (`mag.rs`), the signed operations (`ops.rs`), the conversions to and from floats (`float.rs`) and the
//! conversions to and from text (`text.rs`). `check.rs` holds the checks, and the driver that
//! `tools/compare_bigint.py` uses.

mod float;
mod mag;
mod ops;
mod text;
#[doc(hidden)]
pub mod check;

pub(crate) use float::f64_parts;
use std::cmp::Ordering;

/// The most bits a BigInt may have. V8 allows 2^30 and multiplies faster than the schoolbook method; here the product
/// of two numbers of 2^19 bits (a result at the limit) takes about 0.06 s in a release build, and an operation that
/// would give more than this many bits is an error (`BigError::TooBig`, a `RangeError` in the language).
pub const MAX_BITS: usize = 1 << 20;

/// What an operation refuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BigError {
    /// The result would have more than `MAX_BITS` bits (a `RangeError`, "Maximum BigInt size exceeded").
    TooBig,
    /// A division or a remainder by zero (a `RangeError`, "Division by zero").
    DivisionByZero,
    /// A negative exponent (a `RangeError`, "Exponent must be non-negative").
    NegativeExponent,
}

impl BigError {
    pub fn message(self) -> &'static str {
        match self {
            BigError::TooBig => "Maximum BigInt size exceeded",
            BigError::DivisionByZero => "Division by zero",
            BigError::NegativeExponent => "Exponent must be non-negative",
        }
    }
}

/// An arbitrary-precision integer: a sign and a magnitude of 64-bit limbs, least significant first, with no zero limb
/// at the top. Zero is never negative.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BigInt {
    neg: bool,
    mag: Vec<u64>,
}

pub type BigResult = Result<BigInt, BigError>;

impl BigInt {
    /// The value from a sign and a magnitude; zero loses its sign.
    pub(crate) fn make(neg: bool, mut mag: Vec<u64>) -> BigInt {
        mag::trim(&mut mag);
        let neg = neg && !mag.is_empty();
        BigInt { neg, mag }
    }

    /// `Ok(self)` if it fits in `MAX_BITS` bits.
    pub(crate) fn checked(self) -> BigResult {
        if mag::bit_len(&self.mag) > MAX_BITS {
            Err(BigError::TooBig)
        } else {
            Ok(self)
        }
    }

    pub fn zero() -> BigInt {
        BigInt { neg: false, mag: Vec::new() }
    }

    pub fn from_u64(v: u64) -> BigInt {
        BigInt::make(false, vec![v])
    }

    pub fn from_i64(v: i64) -> BigInt {
        BigInt::make(v < 0, vec![v.unsigned_abs()])
    }

    pub fn is_zero(&self) -> bool {
        self.mag.is_empty()
    }

    pub fn is_negative(&self) -> bool {
        self.neg
    }

    /// The bits of the magnitude, up to the highest one that is set.
    pub fn bit_len(&self) -> usize {
        mag::bit_len(&self.mag)
    }

    /// Whether the magnitude is odd.
    pub fn is_odd(&self) -> bool {
        self.mag.first().map(|d| d & 1 == 1).unwrap_or(false)
    }

    /// The value, if it fits in an `i64`.
    pub fn to_i64(&self) -> Option<i64> {
        match self.mag.len() {
            0 => Some(0),
            1 => {
                let m = self.mag[0];
                if self.neg {
                    if m <= 1u64 << 63 {
                        Some((m as i64).wrapping_neg())
                    } else {
                        None
                    }
                } else if m < 1u64 << 63 {
                    Some(m as i64)
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    pub fn cmp(&self, o: &BigInt) -> Ordering {
        match (self.neg, o.neg) {
            (false, true) => Ordering::Greater,
            (true, false) => Ordering::Less,
            (false, false) => mag::cmp(&self.mag, &o.mag),
            (true, true) => mag::cmp(&o.mag, &self.mag),
        }
    }
}
