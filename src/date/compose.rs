// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT AND BSD-3-Clause
//
// A port of the composers of V8's `DateParser` (src/date/dateparser.h and dateparser-inl.h: BSD-3-Clause, Copyright the
// V8 project authors; see LICENSE-V8).

//! The three composers of V8's `DateParser`: they collect the numbers of a date text and say, at the end, which are the
//! year, the month and the day, the time, and the offset of the zone (and refuse what is not a date or a time).

pub(super) const NONE: i32 = i32::MAX;
/// V8's `Smi::kMaxValue` on a 64-bit build without pointer compression, which is what Node is.
pub(super) const SMI_MAX: u32 = 0x7FFF_FFFF;

pub(super) fn between(x: i32, lo: i32, hi: i32) -> bool {
    (x.wrapping_sub(lo) as u32) <= (hi.wrapping_sub(lo) as u32)
}

pub(super) fn is_minute(x: i32) -> bool {
    between(x, 0, 59)
}
pub(super) fn is_hour(x: i32) -> bool {
    between(x, 0, 23)
}
pub(super) fn is_second(x: i32) -> bool {
    between(x, 0, 59)
}
pub(super) fn is_month(x: i32) -> bool {
    between(x, 1, 12)
}
pub(super) fn is_day(x: i32) -> bool {
    between(x, 1, 31)
}

pub(super) struct TimeZoneComposer {
    pub(super) sign: i32,
    pub(super) hour: i32,
    pub(super) minute: i32,
}

impl TimeZoneComposer {
    pub(super) fn new() -> TimeZoneComposer {
        TimeZoneComposer { sign: NONE, hour: NONE, minute: NONE }
    }
    pub(super) fn set(&mut self, offset_in_hours: i32) {
        self.sign = if offset_in_hours < 0 { -1 } else { 1 };
        self.hour = offset_in_hours * self.sign;
        self.minute = 0;
    }
    pub(super) fn set_sign(&mut self, sign: i32) {
        self.sign = if sign < 0 { -1 } else { 1 };
    }
    pub(super) fn is_expecting(&self, n: i32) -> bool {
        self.hour != NONE && self.minute == NONE && is_minute(n)
    }
    pub(super) fn is_utc(&self) -> bool {
        self.hour == 0 && self.minute == 0
    }
    pub(super) fn is_empty(&self) -> bool {
        self.hour == NONE
    }
    /// The offset in seconds, or NaN when no zone was given.
    pub(super) fn write(&mut self) -> Option<f64> {
        if self.sign == NONE {
            return Some(f64::NAN);
        }
        if self.hour == NONE {
            self.hour = 0;
        }
        if self.minute == NONE {
            self.minute = 0;
        }
        let total = (self.hour as u32).wrapping_mul(3600).wrapping_add((self.minute as u32).wrapping_mul(60));
        if total > SMI_MAX {
            return None;
        }
        let seconds = total as i32;
        Some(if self.sign < 0 { -seconds } else { seconds } as f64)
    }
}

pub(super) struct TimeComposer {
    comp: [i32; 4],
    index: usize,
    pub(super) hour_offset: i32,
}

impl TimeComposer {
    pub(super) fn new() -> TimeComposer {
        TimeComposer { comp: [0; 4], index: 0, hour_offset: NONE }
    }
    pub(super) fn is_empty(&self) -> bool {
        self.index == 0
    }
    pub(super) fn is_expecting(&self, n: i32) -> bool {
        (self.index == 1 && is_minute(n)) || (self.index == 2 && is_second(n)) || (self.index == 3 && between(n, 0, 999))
    }
    pub(super) fn add(&mut self, n: i32) -> bool {
        if self.index < 4 {
            self.comp[self.index] = n;
            self.index += 1;
            true
        } else {
            false
        }
    }
    pub(super) fn add_final(&mut self, n: i32) -> bool {
        if !self.add(n) {
            return false;
        }
        while self.index < 4 {
            self.comp[self.index] = 0;
            self.index += 1;
        }
        true
    }
    /// The hour, minute, second and millisecond, or `None` for a time that does not exist.
    pub(super) fn write(&mut self) -> Option<[i32; 4]> {
        while self.index < 4 {
            self.comp[self.index] = 0;
            self.index += 1;
        }
        let mut hour = self.comp[0];
        let minute = self.comp[1];
        let second = self.comp[2];
        let millisecond = self.comp[3];
        if self.hour_offset != NONE {
            if !between(hour, 0, 12) {
                return None;
            }
            hour %= 12;
            hour += self.hour_offset;
        }
        if !is_hour(hour) || !is_minute(minute) || !is_second(second) || !between(millisecond, 0, 999) {
            // A 24th hour is allowed if the minutes, seconds and milliseconds are 0.
            if hour != 24 || minute != 0 || second != 0 || millisecond != 0 {
                return None;
            }
        }
        Some([hour, minute, second, millisecond])
    }
}

pub(super) struct DayComposer {
    comp: [i32; 3],
    index: usize,
    pub(super) named_month: i32,
    pub(super) is_iso_date: bool,
}

impl DayComposer {
    pub(super) fn new() -> DayComposer {
        DayComposer { comp: [0; 3], index: 0, named_month: NONE, is_iso_date: false }
    }
    pub(super) fn is_empty(&self) -> bool {
        self.index == 0
    }
    pub(super) fn add(&mut self, n: i32) -> bool {
        if self.index < 3 {
            self.comp[self.index] = n;
            self.index += 1;
            true
        } else {
            false
        }
    }
    /// The year, month (0 to 11) and day, or `None`. The unused components are 1 first, so that `index` is 3 when the
    /// tests below are made: a date of two parts ("3/1") has the year 2001, as V8 gives it.
    pub(super) fn write(&mut self) -> Option<[i32; 3]> {
        if self.index < 1 {
            return None;
        }
        while self.index < 3 {
            self.comp[self.index] = 1;
            self.index += 1;
        }
        let mut year = 0;
        let month;
        let day;
        if self.named_month == NONE {
            if self.is_iso_date || (self.index == 3 && !is_day(self.comp[0])) {
                year = self.comp[0];
                month = self.comp[1];
                day = self.comp[2];
            } else {
                month = self.comp[0];
                day = self.comp[1];
                if self.index == 3 {
                    year = self.comp[2];
                }
            }
        } else {
            month = self.named_month;
            if self.index == 1 {
                day = self.comp[0];
            } else if !is_day(self.comp[0]) {
                year = self.comp[0];
                day = self.comp[1];
            } else {
                day = self.comp[0];
                year = self.comp[1];
            }
        }
        if !self.is_iso_date {
            if between(year, 0, 49) {
                year += 2000;
            } else if between(year, 50, 99) {
                year += 1900;
            }
        }
        if !is_month(month) || !is_day(day) {
            return None;
        }
        Some([year, month - 1, day])
    }
}
