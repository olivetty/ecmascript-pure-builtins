// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT AND BSD-3-Clause
//
// A port of V8's `DateParser` (src/date/dateparser.h, dateparser-inl.h and dateparser.cc at the V8 repository's main
// branch, BSD-3-Clause, Copyright the V8 project authors (see LICENSE-V8)) and of `ParseDateTimeString` (src/builtins/builtins-date.cc).
// The structure, the order of the tests and the quirks are kept on purpose: the legacy formats are not in the language, and
// what a page can read is what V8 reads. Each quirk that looks like a mistake (a date of two parts gets the year 2001, a
// NUL ends the text) is V8's, and tools/compare_date.py checks it against Node.

//! `Date.parse`: the date-time string format of ECMA-262 (21.4.1.32) and the legacy formats of the engines.

use super::time::{make_date, make_day, make_time, time_clip};
use super::MAX_TIME;
use super::compose::*;
use super::scan::*;

/// The ES5 date-time string (`YYYY-MM-DDTHH:mm:ss.sssZ` and its shortenings) as far as it goes. Returns the token to go on
/// with in the legacy parser, `end` if the whole text was read, or an invalid token if the text cannot be a date.
fn parse_es5(scanner: &mut Scanner, day: &mut DayComposer, time: &mut TimeComposer, tz: &mut TimeZoneComposer) -> Token {
    if scanner.peek().is_ascii_sign() {
        // Keep the sign token, to pass it to the legacy parser if it is not used.
        let sign_token = scanner.next();
        if !scanner.peek().is_fixed_length_number(6) {
            return sign_token;
        }
        let sign = sign_token.ascii_sign();
        let year = scanner.next().value;
        if sign < 0 && year == 0 {
            return sign_token;
        }
        day.add(sign * year);
    } else if scanner.peek().is_fixed_length_number(4) {
        let year = scanner.next().value;
        day.add(year);
    } else {
        return scanner.next();
    }
    if scanner.skip_symbol(b'-') {
        if !scanner.peek().is_fixed_length_number(2) || !is_month(scanner.peek().value) {
            return scanner.next();
        }
        let month = scanner.next().value;
        day.add(month);
        if scanner.skip_symbol(b'-') {
            if !scanner.peek().is_fixed_length_number(2) || !is_day(scanner.peek().value) {
                return scanner.next();
            }
            let d = scanner.next().value;
            day.add(d);
        }
    }
    // The optional time: 'T'HH':'mm[':'ss['.'sss]]Z
    if !scanner.peek().is_keyword_type(KW_TIME_SEPARATOR) {
        if !scanner.peek().is_end() {
            return scanner.next();
        }
    } else {
        scanner.next();
        if !scanner.peek().is_fixed_length_number(2) || !between(scanner.peek().value, 0, 24) {
            return token(TAG_INVALID, 0, -1);
        }
        // 24:00[:00[.000]] is allowed, and no other time that starts with 24.
        let hour_is_24 = scanner.peek().value == 24;
        let hour = scanner.next().value;
        time.add(hour);
        if !scanner.skip_symbol(b':') {
            return token(TAG_INVALID, 0, -1);
        }
        if !scanner.peek().is_fixed_length_number(2) || !is_minute(scanner.peek().value) || (hour_is_24 && scanner.peek().value > 0) {
            return token(TAG_INVALID, 0, -1);
        }
        let minute = scanner.next().value;
        time.add(minute);
        if scanner.skip_symbol(b':') {
            if !scanner.peek().is_fixed_length_number(2) || !is_second(scanner.peek().value) || (hour_is_24 && scanner.peek().value > 0) {
                return token(TAG_INVALID, 0, -1);
            }
            let second = scanner.next().value;
            time.add(second);
            if scanner.skip_symbol(b'.') {
                if !scanner.peek().is_number() || (hour_is_24 && scanner.peek().value > 0) {
                    return token(TAG_INVALID, 0, -1);
                }
                // More or fewer than three digits are allowed.
                let ms = read_milliseconds(scanner.next());
                time.add(ms);
            }
        }
        // The optional zone: 'Z' | ('+'|'-')hh':'mm
        if scanner.peek().is_keyword_z() {
            scanner.next();
            tz.set(0);
        } else if scanner.peek().is_symbol(b'+') || scanner.peek().is_symbol(b'-') {
            let plus = scanner.next().value == b'+' as i32;
            tz.set_sign(if plus { 1 } else { -1 });
            if scanner.peek().is_fixed_length_number(4) {
                // hhmm, an extension.
                let hourmin = scanner.next().value;
                let hour = hourmin / 100;
                let min = hourmin % 100;
                if !is_hour(hour) || !is_minute(min) {
                    return token(TAG_INVALID, 0, -1);
                }
                tz.hour = hour;
                tz.minute = min;
            } else {
                if !scanner.peek().is_fixed_length_number(2) || !is_hour(scanner.peek().value) {
                    return token(TAG_INVALID, 0, -1);
                }
                tz.hour = scanner.next().value;
                if !scanner.skip_symbol(b':') {
                    return token(TAG_INVALID, 0, -1);
                }
                if !scanner.peek().is_fixed_length_number(2) || !is_minute(scanner.peek().value) {
                    return token(TAG_INVALID, 0, -1);
                }
                tz.minute = scanner.next().value;
            }
        }
        if !scanner.peek().is_end() {
            return token(TAG_INVALID, 0, -1);
        }
    }
    // A date without a time and without a zone is UTC; with a time and no zone it is local time (UTC here).
    if tz.is_empty() && time.is_empty() {
        tz.set(0);
    }
    day.is_iso_date = true;
    token(TAG_END, 0, -1)
}

/// The fields of the date (year, month, day, hour, minute, second, millisecond, and the offset in seconds or NaN), or
/// `None` if the text is not a date.
fn parse_fields(text: &[u16]) -> Option<[f64; 8]> {
    let mut scanner = Scanner::new(text);
    let mut tz = TimeZoneComposer::new();
    let mut time = TimeComposer::new();
    let mut day = DayComposer::new();
    // First as far as it goes as an ES5 date-time string; what is left goes to the legacy parser.
    let unhandled = parse_es5(&mut scanner, &mut day, &mut time, &mut tz);
    if unhandled.is_invalid() {
        return None;
    }
    let mut has_read_number = !day.is_empty();
    let mut t = unhandled;
    while !t.is_end() {
        if t.is_number() {
            has_read_number = true;
            let n = t.value;
            if scanner.skip_symbol(b':') {
                if scanner.skip_symbol(b':') {
                    // n and "::"
                    if !time.is_empty() {
                        return None;
                    }
                    time.add(n);
                    time.add(0);
                } else {
                    // n and ":"
                    if !time.add(n) {
                        return None;
                    }
                    if scanner.peek().is_symbol(b'.') {
                        scanner.next();
                    }
                }
            } else if scanner.skip_symbol(b'.') && time.is_expecting(n) {
                time.add(n);
                if !scanner.peek().is_number() {
                    return None;
                }
                let ms = read_milliseconds(scanner.next());
                if ms < 0 {
                    return None;
                }
                time.add_final(ms);
            } else if tz.is_expecting(n) {
                tz.minute = n;
            } else if time.is_expecting(n) {
                time.add_final(n);
                // Only the end, white space, "Z", "+" or "-" may follow the end of the time.
                let peek = scanner.peek();
                if !peek.is_end() && !peek.is_white_space() && !peek.is_keyword_z() && !peek.is_ascii_sign() {
                    return None;
                }
            } else {
                if !day.add(n) {
                    return None;
                }
                scanner.skip_symbol(b'-');
            }
        } else if t.is_keyword() {
            // A word: a sequence of characters from 'A' up.
            let kind = t.tag;
            let value = t.value;
            if kind == KW_AM_PM && !time.is_empty() {
                time.hour_offset = value;
            } else if kind == KW_MONTH_NAME {
                day.named_month = value;
                scanner.skip_symbol(b'-');
            } else if kind == KW_TIME_ZONE_NAME && has_read_number {
                tz.set(value);
            } else {
                // A word that means nothing is refused once a number has been read, and before it must not touch it.
                if has_read_number {
                    return None;
                }
                if scanner.peek().is_number() {
                    return None;
                }
            }
        } else if t.is_ascii_sign() && (tz.is_utc() || !time.is_empty()) {
            // A UTC offset: only after UTC or a time.
            tz.set_sign(t.ascii_sign());
            let mut n = 0;
            let mut length = 0;
            if scanner.peek().is_number() {
                let next_token = scanner.next();
                length = next_token.length;
                n = next_token.value;
            }
            has_read_number = true;
            if scanner.peek().is_symbol(b':') {
                tz.hour = n;
                tz.minute = NONE;
            } else if length == 2 || length == 1 {
                // GMT-8
                tz.hour = n;
                tz.minute = 0;
            } else if length == 4 || length == 3 {
                // hhmm
                tz.hour = n / 100;
                tz.minute = n % 100;
            } else {
                return None;
            }
        } else if (t.is_ascii_sign() || t.is_symbol(b')')) && has_read_number {
            // A sign that is not an offset, or a ")" with no "(", is refused once a number has been read.
            return None;
        }
        // Anything else, and white space, is ignored.
        t = scanner.next();
    }
    let date = day.write()?;
    let clock = time.write()?;
    let offset = tz.write()?;
    Some([
        date[0] as f64,
        date[1] as f64,
        date[2] as f64,
        clock[0] as f64,
        clock[1] as f64,
        clock[2] as f64,
        clock[3] as f64,
        offset,
    ])
}

/// `Date.parse(text)`: the time value, or NaN. A text without a zone that is not a date alone is local time, which is UTC.
pub fn parse(text: &[u16]) -> f64 {
    let out = match parse_fields(text) {
        Some(o) => o,
        None => return f64::NAN,
    };
    let day = make_day(out[0], out[1], out[2]);
    let time = make_time(out[3], out[4], out[5], out[6]);
    let mut date = make_date(day, time);
    if out[7].is_nan() {
        // Local time to UTC. V8 refuses a date that is far outside the range before it asks the zone.
        let limit = MAX_TIME + 86400000.0;
        if !(date >= -limit && date <= limit) {
            return f64::NAN;
        }
    } else {
        date -= out[7] * 1000.0;
    }
    time_clip(date)
}
