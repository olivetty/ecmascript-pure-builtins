// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT

//! The text of a time value: `toISOString`, `toString`, `toDateString`, `toTimeString`, `toUTCString` (ECMA-262,
//! 21.4.4.36 and 21.4.4.41). Local time is UTC (`GMT+0000 (Coordinated Universal Time)`, as V8 writes it under `TZ=UTC`).

use super::time::{fields, Fields};

const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// A year as `DateString` writes it: at least four digits, and a minus sign for a year before 0.
fn year_text(year: i64) -> String {
    if year < 0 {
        format!("-{:04}", -year)
    } else {
        format!("{:04}", year)
    }
}

fn date_part(f: &Fields) -> String {
    format!("{} {} {:02} {}", DAYS[f.weekday as usize], MONTHS[f.month as usize], f.day, year_text(f.year))
}

fn time_part(f: &Fields) -> String {
    format!("{:02}:{:02}:{:02} GMT+0000 (Coordinated Universal Time)", f.hour, f.minute, f.second)
}

/// `Date.prototype.toISOString`: `None` for an invalid date (the language throws a RangeError). A year outside 0 to 9999
/// has a sign and six digits.
pub fn to_iso_string(t: f64) -> Option<String> {
    let f = fields(t)?;
    let year = if f.year >= 0 && f.year <= 9999 {
        format!("{:04}", f.year)
    } else if f.year < 0 {
        format!("-{:06}", -f.year)
    } else {
        format!("+{:06}", f.year)
    };
    Some(format!(
        "{}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z",
        year,
        f.month + 1,
        f.day,
        f.hour,
        f.minute,
        f.second,
        f.millisecond
    ))
}

/// `Date.prototype.toString`.
pub fn to_string(t: f64) -> String {
    match fields(t) {
        Some(f) => format!("{} {}", date_part(&f), time_part(&f)),
        None => "Invalid Date".to_string(),
    }
}

/// `Date.prototype.toDateString`.
pub fn to_date_string(t: f64) -> String {
    match fields(t) {
        Some(f) => date_part(&f),
        None => "Invalid Date".to_string(),
    }
}

/// `Date.prototype.toTimeString`.
pub fn to_time_string(t: f64) -> String {
    match fields(t) {
        Some(f) => time_part(&f),
        None => "Invalid Date".to_string(),
    }
}

/// `Date.prototype.toUTCString` (`Tue, 01 Mar 2022 10:00:00 GMT`).
pub fn to_utc_string(t: f64) -> String {
    match fields(t) {
        Some(f) => format!(
            "{}, {:02} {} {} {:02}:{:02}:{:02} GMT",
            DAYS[f.weekday as usize],
            f.day,
            MONTHS[f.month as usize],
            year_text(f.year),
            f.hour,
            f.minute,
            f.second
        ),
        None => "Invalid Date".to_string(),
    }
}
