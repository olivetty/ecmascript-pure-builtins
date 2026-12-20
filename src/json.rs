// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT

//! JSON the parts of `JSON.parse` and `JSON.stringify` that need no interpreter.
//!
//! - `parse.rs`: the text of JSON (ECMA-404, and `JSON.parse` of ECMA-262, 25.5.1) to a tree of `JsonValue`, in UTF-16
//!   units, by a loop and a stack of its own: a text of a million `[` is an error that says so, not a crash.
//! - `print.rs`: `QuoteJSONString`, which also `JSON.stringify` of a string is, and the text of a tree with the
//!   indentation that `JSON.stringify(value, null, gap)` writes, with `Number::toString` for its numbers.
//!
//! What waits for the interpreter: `reviver` and `replacer`, `toJSON`, the properties of real objects, and the rest of
//! what `JSON.stringify` does to values that are not JSON (`undefined`, functions, symbols, cycles). The tree keeps the
//! pairs of an object as the text gave them; `properties` gives them as a JavaScript object holds them (a repeated key
//! once, with the last value at the first place; the keys that are array indices first, in order), which is what an
//! interpreter builds from them and what `stringify` writes.

#[doc(hidden)]
pub mod check;
mod parse;
mod print;

pub use parse::{parse, properties};
pub use print::{quote, stringify};

/// A JSON value. Strings are UTF-16: JSON text may hold a lone surrogate, as `"\ud800"`.
#[derive(Clone, Debug, PartialEq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Number(f64),
    String(Vec<u16>),
    Array(Vec<JsonValue>),
    /// The pairs in the order of the text, a repeated key as often as it is written.
    Object(Vec<(Vec<u16>, JsonValue)>),
}

impl Drop for JsonValue {
    /// A tree a million levels deep must not be dropped by a million nested calls: the children are moved out to a list
    /// that a loop empties, so that each value is dropped with nothing inside it.
    fn drop(&mut self) {
        let mut pending: Vec<JsonValue> = Vec::new();
        take_children(self, &mut pending);
        while let Some(mut value) = pending.pop() {
            take_children(&mut value, &mut pending);
        }
    }
}

fn take_children(value: &mut JsonValue, into: &mut Vec<JsonValue>) {
    match value {
        JsonValue::Array(items) => into.append(items),
        JsonValue::Object(pairs) => {
            for (_, child) in pairs.drain(..) {
                into.push(child);
            }
        }
        _ => {}
    }
}

/// Nesting deeper than this is refused. V8 has no number (it stops when memory does); a page that nests a million levels
/// is not sending data.
pub const MAX_DEPTH: usize = 1 << 20;

/// Why a text is not JSON, and where (the index of the unit).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum JsonError {
    /// The text ended inside a value.
    End,
    /// This unit is not allowed here (including a control character in a string, a bad escape, and anything after the
    /// value that is not white space).
    Unexpected(usize),
    /// More than `MAX_DEPTH` levels.
    TooDeep,
}

impl JsonError {
    /// The message of the SyntaxError, in the words that V8 used before 2022 (`Unexpected token } in JSON at position
    /// 5`). V8 now adds a piece of the text and says what it expected; the pages that catch the error read neither.
    pub fn message(&self, text: &[u16]) -> String {
        match *self {
            JsonError::End => "Unexpected end of JSON input".to_string(),
            JsonError::Unexpected(i) => {
                let c = text.get(i).copied().unwrap_or(0);
                let shown = String::from_utf16_lossy(&[c]);
                format!("Unexpected token {} in JSON at position {}", shown, i)
            }
            JsonError::TooDeep => "JSON nested too deeply".to_string(),
        }
    }
}
