// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT
//
// Adapted from lucid-softworks/lumen, crates/lumen/src/bigint.rs at 8d5c43b5353e (MIT, Copyright (c) 2026 Lucid
// Softworks limited; the licence is LICENSE-LUMEN). Changes are listed in CHANGES.md.

//! BigInt and the floats: the exact conversions in both directions and the exact comparison.

use super::*;

/// A finite float as `(negative, mantissa, exponent)`: the value is `mantissa * 2^exponent` (a subnormal included).
/// `None` for NaN and the infinities.
pub(crate) fn f64_parts(n: f64) -> Option<(bool, u64, i32)> {
    let bits = n.to_bits();
    let neg = bits >> 63 == 1;
    let e = ((bits >> 52) & 0x7FF) as i32;
    let frac = bits & ((1u64 << 52) - 1);
    if e == 0x7FF {
        None
    } else if e == 0 {
        Some((neg, frac, -1074))
    } else {
        Some((neg, frac | (1u64 << 52), e - 1075))
    }
}

impl BigInt {
    /// The exact value of an integral finite float; `None` if it has a fraction, or is NaN or infinite.
    pub fn from_f64(n: f64) -> Option<BigInt> {
        let (neg, m, e) = f64_parts(n)?;
        if m == 0 {
            return Some(BigInt::zero());
        }
        if e >= 0 {
            return Some(BigInt::make(neg, mag::shl(&[m], e as usize)));
        }
        let shift = (-e) as u32;
        if shift >= 64 || m & ((1u64 << shift) - 1) != 0 {
            return None;
        }
        Some(BigInt::make(neg, vec![m >> shift]))
    }

    /// The nearest float, a tie going to the even mantissa; infinity if it is too big (`Number(bigint)`).
    pub fn to_f64(&self) -> f64 {
        let bl = self.bit_len();
        if bl == 0 {
            return 0.0;
        }
        let sign = (self.neg as u64) << 63;
        if bl > 1024 {
            return f64::from_bits(sign | (0x7FFu64 << 52));
        }
        // The top 64 bits, with the first one set, and whether any bit below them is set.
        let (top, sticky) = if bl <= 64 {
            (self.mag[0] << (64 - bl), false)
        } else {
            let (shifted, lost) = mag::shr(&self.mag, bl - 64);
            (shifted[0], lost)
        };
        let mut mant = top >> 11;
        let rest = top & 0x7FF;
        let mut exp = bl as i64 - 1;
        let half = 0x400u64;
        if rest > half || (rest == half && (sticky || mant & 1 == 1)) {
            mant += 1;
            if mant == 1u64 << 53 {
                mant >>= 1;
                exp += 1;
            }
        }
        if exp >= 1024 {
            return f64::from_bits(sign | (0x7FFu64 << 52));
        }
        f64::from_bits(sign | (((exp + 1023) as u64) << 52) | (mant & ((1u64 << 52) - 1)))
    }

    /// The exact order of this number and a float; `None` if the float is NaN.
    pub fn cmp_f64(&self, n: f64) -> Option<Ordering> {
        if n.is_nan() {
            return None;
        }
        let (neg, m, e) = match f64_parts(n) {
            Some(parts) => parts,
            None => {
                return Some(if n > 0.0 { Ordering::Less } else { Ordering::Greater });
            }
        };
        // Compare as integers: this * 2^k against m * 2^max(e, 0), where k is how far the float's own scale goes
        // below the point.
        let float_neg = neg && m != 0;
        if self.neg != float_neg {
            return Some(if self.neg { Ordering::Less } else { Ordering::Greater });
        }
        if m == 0 {
            // The float is zero, and the signs agree: this is zero too, or positive.
            return Some(if self.is_zero() { Ordering::Equal } else { Ordering::Greater });
        }
        let k = if e < 0 { (-e) as usize } else { 0 };
        let left = mag::shl(&self.mag, k);
        let right = if e > 0 { mag::shl(&[m], e as usize) } else { vec![m] };
        let order = mag::cmp(&left, &right);
        Some(if self.neg { order.reverse() } else { order })
    }
}
