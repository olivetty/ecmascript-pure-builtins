// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT

//! Numbers and text: the conversions between a JavaScript Number and its text that ECMAScript fixes, as pure
//! functions on `f64` and on UTF-16 units.
//!
//! - `print.rs`: `Number::toString` in base 10 (the shortest digits that read back as the same float, laid out as the
//!   language says) and in any other base (V8's algorithm, which the language leaves to the engine).
//! - `digits.rs`: `toFixed`, `toExponential` and `toPrecision`, exactly, with `BigInt` arithmetic: the language wants
//!   the integer nearest to the exact value, the larger of two at a tie, which no float formatting of Rust gives.
//! - `parse.rs`: `StringToNumber` (`Number("...")` and `+"..."`), `parseFloat` and `parseInt`.
//! - `convert.rs`: `ToInt32`, `ToUint32` and the other integer conversions, by the bits of the float.
//! - `check.rs`: the checks, and the driver that `tools/compare_number.py` uses.
//!
//! The digits of the shortest form come from Rust's `{:e}` (the fewest digits that read back as the same float); the
//! text of a decimal is read by `str::parse::<f64>`, which rounds to the nearest and a tie to the even. What `{:e}`
//! and `parse` do that the language does not (`inf` and `nan` spelled in lower case, `1_0` is not accepted, a bare
//! `.` is not) is cut off before they are called. The comparison with Node (`tools/compare_number.py`) is what
//! says that the two agree.

#[doc(hidden)]
pub mod check;
mod convert;
mod digits;
mod parse;
mod print;
mod shortest;

pub use convert::{to_int16, to_int32, to_int8, to_uint16, to_uint32, to_uint8};
pub use digits::{to_exponential, to_fixed, to_precision};
pub use parse::{parse_float, parse_int, string_to_number};
pub use print::{to_string, to_string_radix};
