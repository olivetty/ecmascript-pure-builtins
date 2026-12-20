// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT AND BSD-3-Clause
//
// `make_day` is V8's (builtins-date.cc, `MakeDay`: BSD-3-Clause, Copyright the V8 project authors), with its bounds (a
// year past a million or a month past ten million is NaN, where the text of the language would go on with big numbers)
// and its integer arithmetic.

//! The time arithmetic of ECMA-262, 21.4.1.

use super::{MAX_TIME, MS_PER_DAY};

const MS_PER_HOUR: f64 = 3600000.0;
const MS_PER_MINUTE: f64 = 60000.0;
const MS_PER_SECOND: f64 = 1000.0;

/// The integer part of `x` (`ToIntegerOrInfinity` for a finite number), with -0 as 0.
fn integer(x: f64) -> f64 {
    x.trunc() + 0.0
}

/// `MakeTime(hour, min, sec, ms)`.
pub fn make_time(hour: f64, min: f64, sec: f64, ms: f64) -> f64 {
    if !(hour.is_finite() && min.is_finite() && sec.is_finite() && ms.is_finite()) {
        return f64::NAN;
    }
    integer(hour) * MS_PER_HOUR + integer(min) * MS_PER_MINUTE + integer(sec) * MS_PER_SECOND + integer(ms)
}

/// The day number of the first day of each month from the start of a year that is not, and that is, a leap year.
const DAY_FROM_MONTH: [i32; 12] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
const DAY_FROM_MONTH_LEAP: [i32; 12] = [0, 31, 60, 91, 121, 152, 182, 213, 244, 274, 305, 335];

/// An offset that keeps `year + YEAR_DELTA` positive for the years that a date can have, so that V8's integer divisions
/// round as floors do. It is -1 modulo 400, as V8's is.
const YEAR_DELTA: i32 = 399999;
const BASE_DAY: i32 = 365 * (1970 + YEAR_DELTA) + (1970 + YEAR_DELTA) / 4 - (1970 + YEAR_DELTA) / 100 + (1970 + YEAR_DELTA) / 400;

/// `MakeDay(year, month, date)`: the day number of that day; the month may be any number, and carries into the year. The
/// divisions are V8's, in 32-bit integers that round toward zero: below the year -399999 (a month of -7,000,000 carries
/// the year there) they are a day off from the arithmetic of the language, and so is Node.
pub fn make_day(year: f64, month: f64, date: f64) -> f64 {
    if !(year >= -1000000.0 && year <= 1000000.0 && month >= -10000000.0 && month <= 10000000.0 && date.is_finite()) {
        return f64::NAN;
    }
    let mut y = year as i32;
    let mut m = month as i32;
    y += m / 12;
    m %= 12;
    if m < 0 {
        m += 12;
        y -= 1;
    }
    let t = y + YEAR_DELTA;
    let mut day_from_year = 365 * t + t / 4 - t / 100 + t / 400 - BASE_DAY;
    if (y % 4 != 0) || (y % 100 == 0 && y % 400 != 0) {
        day_from_year += DAY_FROM_MONTH[m as usize];
    } else {
        day_from_year += DAY_FROM_MONTH_LEAP[m as usize];
    }
    (day_from_year - 1) as f64 + integer(date)
}

/// `MakeDate(day, time)`.
pub fn make_date(day: f64, time: f64) -> f64 {
    if !(day.is_finite() && time.is_finite()) {
        return f64::NAN;
    }
    time + day * MS_PER_DAY
}

/// `TimeClip(time)`: NaN past 8.64e15 in either direction, else the integer part.
pub fn time_clip(time: f64) -> f64 {
    if time >= -MAX_TIME && time <= MAX_TIME {
        integer(time)
    } else {
        f64::NAN
    }
}

/// The fields of a time value (UTC).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fields {
    pub year: i64,
    /// 0 for January.
    pub month: u32,
    /// 1 to 31.
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
    pub millisecond: u32,
    /// 0 for Sunday.
    pub weekday: u32,
}

/// The fields of the time value `t`, or `None` for NaN (and anything that is not a time value).
pub fn fields(t: f64) -> Option<Fields> {
    if !(t >= -MAX_TIME && t <= MAX_TIME) {
        return None;
    }
    let ms = t as i64;
    let days = ms.div_euclid(86400000);
    let in_day = ms.rem_euclid(86400000);
    // civil_from_days (Howard Hinnant): the year, month and day of a day number.
    let z = days + 719468;
    let era = (if z >= 0 { z } else { z - 146096 }) / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + if month <= 2 { 1 } else { 0 };
    Some(Fields {
        year,
        month: (month - 1) as u32,
        day: day as u32,
        hour: (in_day / 3600000) as u32,
        minute: (in_day / 60000 % 60) as u32,
        second: (in_day / 1000 % 60) as u32,
        millisecond: (in_day % 1000) as u32,
        weekday: (days + 4).rem_euclid(7) as u32,
    })
}

/// `Date.UTC(year, month, date, hours, minutes, seconds, ms)` for the arguments given (the later ones default as the
/// language says); a year from 0 to 99 is 1900 more. With no arguments, NaN. `new Date(y, m, ...)` is the same here,
/// since local time is UTC.
pub fn date_utc(args: &[f64]) -> f64 {
    if args.is_empty() {
        return f64::NAN;
    }
    let year = args[0];
    if year.is_nan() {
        return f64::NAN;
    }
    let yi = integer(year);
    let year = if yi >= 0.0 && yi <= 99.0 { 1900.0 + yi } else { year };
    let get = |i: usize, default: f64| -> f64 {
        if i < args.len() {
            args[i]
        } else {
            default
        }
    };
    let day = make_day(year, get(1, 0.0), get(2, 1.0));
    let time = make_time(get(3, 0.0), get(4, 0.0), get(5, 0.0), get(6, 0.0));
    time_clip(make_date(day, time))
}
