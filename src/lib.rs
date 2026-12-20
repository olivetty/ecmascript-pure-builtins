// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT

//! The parts of a JavaScript engine that need no interpreter, as pure functions: BigInt, the conversions between a
//! Number and its text, `Math`, `JSON.parse` and `JSON.stringify`, and `Date` (the time arithmetic, the text of a date,
//! and `Date.parse` with the legacy formats). Each module has the answers of Node (V8) as its yardstick: see
//! `tools/`.
//!
//! Strings are UTF-16 code units (`&[u16]`), as in the language, and numbers are `f64`.

pub mod bigint;
pub mod date;
pub mod json;
pub mod math;
pub mod number;
mod jstr;
