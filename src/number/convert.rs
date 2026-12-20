// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT

//! The integer conversions of ECMAScript (7.1.6 to 7.1.12): the value cut to an integer, then taken modulo a power of
//! two. Done on the bits of the float: no float operation, so none of them can fail.

use crate::bigint::f64_parts;

/// The integer part of `x`, modulo 2^64, as a two's complement number; NaN and the infinities give 0.
fn modulo_2_64(x: f64) -> u64 {
    let (neg, m, e) = match f64_parts(x) {
        Some(parts) => parts,
        None => return 0,
    };
    let magnitude: u64 = if e >= 0 {
        if e >= 64 {
            0
        } else {
            ((m as u128) << e) as u64
        }
    } else if -e >= 64 {
        0
    } else {
        m >> ((-e) as u32)
    };
    if neg {
        magnitude.wrapping_neg()
    } else {
        magnitude
    }
}

/// `ToUint32`.
pub fn to_uint32(x: f64) -> u32 {
    modulo_2_64(x) as u32
}

/// `ToInt32`.
pub fn to_int32(x: f64) -> i32 {
    modulo_2_64(x) as u32 as i32
}

/// `ToUint16`.
pub fn to_uint16(x: f64) -> u16 {
    modulo_2_64(x) as u16
}

/// `ToInt16`.
pub fn to_int16(x: f64) -> i16 {
    modulo_2_64(x) as u16 as i16
}

/// `ToUint8`.
pub fn to_uint8(x: f64) -> u8 {
    modulo_2_64(x) as u8
}

/// `ToInt8`.
pub fn to_int8(x: f64) -> i8 {
    modulo_2_64(x) as u8 as i8
}
