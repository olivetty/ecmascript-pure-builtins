// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT

//! `Date`: the time arithmetic and the text of a date that ECMA-262 (21.4.1 and 21.4.4) fixes,
//! as pure functions on time values (`f64`, milliseconds since 1970-01-01T00:00:00Z, or NaN).
//!
//! - `time.rs`: `MakeTime`, `MakeDay`, `MakeDate`, `TimeClip`, and the fields of a time value (year, month, day, hour,
//!   minute, second, millisecond, day of the week).
//! - `scan.rs`, `compose.rs`, `parse.rs`: `Date.parse`, a port of V8's `DateParser` (the tokens, the composers of the
//!   date, the time and the zone, and the two parsers that read them): the ISO format of the language, and the legacy formats that
//!   engines read (`Mar 1, 2022 10:00 AM`, `Tue, 01 Mar 2022 10:00:00 GMT`, `3/1/2022`...), which the language leaves to
//!   the engine and which pages rely on.
//! - `format.rs`: `toISOString`, `toString`, `toDateString`, `toTimeString`, `toUTCString`.
//!
//! The local time zone is UTC, as in a headless browser with `TZ=UTC`: the result does not depend on where the code
//! runs. A zone with rules (offsets and their changes) is not here; every function takes and gives UTC, and the places
//! where local time enters are named in `parse.rs` and in the `to_string` family. `toLocale*String` and
//! `Intl.DateTimeFormat` are not here.

#[doc(hidden)]
pub mod check;
mod compose;
mod format;
mod parse;
mod scan;
mod time;

pub use format::{to_date_string, to_iso_string, to_string, to_time_string, to_utc_string};
pub use parse::parse;
pub use time::{date_utc, fields, make_date, make_day, make_time, time_clip, Fields};

pub const MS_PER_DAY: f64 = 86400000.0;
/// The largest time value: 100,000,000 days after the epoch.
pub const MAX_TIME: f64 = 8.64e15;
