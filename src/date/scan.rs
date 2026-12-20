// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT AND BSD-3-Clause
//
// A port of the scanner of V8's `DateParser` (src/date/dateparser.h, dateparser-inl.h and dateparser.cc: BSD-3-Clause,
// Copyright the V8 project authors; see LICENSE-V8).

//! The tokens of a date text: V8's `DateParser` scanner (the reader of characters, the keyword table, the numerals and the
//! words), which the ES5 parser and the legacy loop of `parse.rs` read from.

use crate::jstr::is_space_unit;

pub(super) const MAX_SIGNIFICANT_DIGITS: i32 = 9;

// The types of keyword (V8's `KeywordType`), which are also the tags of the tokens that are keywords.
pub(super) const KW_INVALID: i32 = 0;
pub(super) const KW_MONTH_NAME: i32 = 1;
pub(super) const KW_TIME_ZONE_NAME: i32 = 2;
pub(super) const KW_TIME_SEPARATOR: i32 = 3;
pub(super) const KW_AM_PM: i32 = 4;

// The tags of the other tokens.
pub(super) const TAG_INVALID: i32 = -6;
pub(super) const TAG_UNKNOWN: i32 = -5;
pub(super) const TAG_WHITE_SPACE: i32 = -4;
pub(super) const TAG_NUMBER: i32 = -3;
pub(super) const TAG_SYMBOL: i32 = -2;
pub(super) const TAG_END: i32 = -1;

/// V8's `IsWhiteSpace`: the white space of the language without the line terminators.
pub(super) fn is_white_space_char(ch: u32) -> bool {
    ch < 0x10000 && is_space_unit(ch as u16) && ch != 0x0A && ch != 0x0D && ch != 0x2028 && ch != 0x2029
}

/// The keywords: a prefix of three letters (zero-padded), the type and the value.
pub(super) const KEYWORD_COUNT: usize = 27;

pub(super) fn keyword(i: usize) -> ([u8; 3], i32, i32) {
    match i {
        0 => ([b'j', b'a', b'n'], KW_MONTH_NAME, 1),
        1 => ([b'f', b'e', b'b'], KW_MONTH_NAME, 2),
        2 => ([b'm', b'a', b'r'], KW_MONTH_NAME, 3),
        3 => ([b'a', b'p', b'r'], KW_MONTH_NAME, 4),
        4 => ([b'm', b'a', b'y'], KW_MONTH_NAME, 5),
        5 => ([b'j', b'u', b'n'], KW_MONTH_NAME, 6),
        6 => ([b'j', b'u', b'l'], KW_MONTH_NAME, 7),
        7 => ([b'a', b'u', b'g'], KW_MONTH_NAME, 8),
        8 => ([b's', b'e', b'p'], KW_MONTH_NAME, 9),
        9 => ([b'o', b'c', b't'], KW_MONTH_NAME, 10),
        10 => ([b'n', b'o', b'v'], KW_MONTH_NAME, 11),
        11 => ([b'd', b'e', b'c'], KW_MONTH_NAME, 12),
        12 => ([b'a', b'm', 0], KW_AM_PM, 0),
        13 => ([b'p', b'm', 0], KW_AM_PM, 12),
        14 => ([b'u', b't', 0], KW_TIME_ZONE_NAME, 0),
        15 => ([b'u', b't', b'c'], KW_TIME_ZONE_NAME, 0),
        16 => ([b'z', 0, 0], KW_TIME_ZONE_NAME, 0),
        17 => ([b'g', b'm', b't'], KW_TIME_ZONE_NAME, 0),
        18 => ([b'c', b'd', b't'], KW_TIME_ZONE_NAME, -5),
        19 => ([b'c', b's', b't'], KW_TIME_ZONE_NAME, -6),
        20 => ([b'e', b'd', b't'], KW_TIME_ZONE_NAME, -4),
        21 => ([b'e', b's', b't'], KW_TIME_ZONE_NAME, -5),
        22 => ([b'm', b'd', b't'], KW_TIME_ZONE_NAME, -6),
        23 => ([b'm', b's', b't'], KW_TIME_ZONE_NAME, -7),
        24 => ([b'p', b'd', b't'], KW_TIME_ZONE_NAME, -7),
        25 => ([b'p', b's', b't'], KW_TIME_ZONE_NAME, -8),
        26 => ([b't', 0, 0], KW_TIME_SEPARATOR, 0),
        _ => ([0, 0, 0], KW_INVALID, 0),
    }
}

/// The index of the word among the keywords, or `KEYWORD_COUNT` for none (which reads as type `KW_INVALID`, value 0). A word
/// longer than its keyword is allowed for month names only ("March", "Sept").
pub(super) fn lookup(prefix: &[u32; 3], len: i32) -> usize {
    let mut i = 0;
    while i < KEYWORD_COUNT {
        let (name, kind, _) = keyword(i);
        let mut j = 0;
        while j < 3 && prefix[j] == name[j] as u32 {
            j += 1;
        }
        if j == 3 && (len <= 3 || kind == KW_MONTH_NAME) {
            return i;
        }
        i += 1;
    }
    i
}

#[derive(Clone, Copy)]
pub(super) struct Token {
    pub(super) tag: i32,
    pub(super) length: i32,
    pub(super) value: i32,
}

impl Token {
    pub(super) fn is_invalid(&self) -> bool {
        self.tag == TAG_INVALID
    }
    pub(super) fn is_number(&self) -> bool {
        self.tag == TAG_NUMBER
    }
    pub(super) fn is_symbol_any(&self) -> bool {
        self.tag == TAG_SYMBOL
    }
    pub(super) fn is_white_space(&self) -> bool {
        self.tag == TAG_WHITE_SPACE
    }
    pub(super) fn is_end(&self) -> bool {
        self.tag == TAG_END
    }
    pub(super) fn is_keyword(&self) -> bool {
        self.tag >= 0
    }
    pub(super) fn is_symbol(&self, c: u8) -> bool {
        self.is_symbol_any() && self.value == c as i32
    }
    pub(super) fn is_keyword_type(&self, kind: i32) -> bool {
        self.tag == kind
    }
    pub(super) fn is_fixed_length_number(&self, length: i32) -> bool {
        self.is_number() && self.length == length
    }
    pub(super) fn is_ascii_sign(&self) -> bool {
        self.tag == TAG_SYMBOL && (self.value == b'-' as i32 || self.value == b'+' as i32)
    }
    /// 1 for `+`, -1 for `-`.
    pub(super) fn ascii_sign(&self) -> i32 {
        44 - self.value
    }
    pub(super) fn is_keyword_z(&self) -> bool {
        self.is_keyword_type(KW_TIME_ZONE_NAME) && self.length == 1 && self.value == 0
    }
}

pub(super) fn token(tag: i32, length: i32, value: i32) -> Token {
    Token { tag, length, value }
}

/// The text as characters, with 0 after the end (and a NUL in the text ends the date, as in V8).
pub(super) struct Reader<'a> {
    text: &'a [u16],
    index: i32,
    ch: u32,
}

impl<'a> Reader<'a> {
    pub(super) fn new(text: &'a [u16]) -> Reader<'a> {
        let mut r = Reader { text, index: 0, ch: 0 };
        r.next();
        r
    }
    pub(super) fn position(&self) -> i32 {
        self.index
    }
    pub(super) fn next(&mut self) {
        self.ch = if (self.index as usize) < self.text.len() { self.text[self.index as usize] as u32 } else { 0 };
        self.index += 1;
    }
    pub(super) fn is_digit(&self) -> bool {
        self.ch >= 0x30 && self.ch <= 0x39
    }
    pub(super) fn is_alpha_or_above(&self) -> bool {
        self.ch >= 0x41
    }
    /// A string of digits as an unsigned number: leading zeros skipped, and only the first nine digits count.
    pub(super) fn read_unsigned_numeral(&mut self) -> i32 {
        let mut n: i32 = 0;
        let mut i = 0;
        while self.ch == 0x30 {
            self.next();
        }
        while self.is_digit() {
            if i < MAX_SIGNIFICANT_DIGITS {
                n = n * 10 + (self.ch - 0x30) as i32;
            }
            i += 1;
            self.next();
        }
        n
    }
    /// A word (characters from 'A' up that are not white space): its first three characters in lower case, and its length.
    pub(super) fn read_word(&mut self, prefix: &mut [u32; 3]) -> i32 {
        let mut len = 0;
        while self.is_alpha_or_above() && !is_white_space_char(self.ch) {
            if len < 3 {
                prefix[len as usize] = self.ch | 0x20;
            }
            self.next();
            len += 1;
        }
        len
    }
    pub(super) fn skip(&mut self, c: u32) -> bool {
        if self.ch == c {
            self.next();
            true
        } else {
            false
        }
    }
    pub(super) fn skip_white_space(&mut self) -> bool {
        if self.ch < 0x10000 && is_space_unit(self.ch as u16) {
            self.next();
            true
        } else {
            false
        }
    }
    pub(super) fn skip_parentheses(&mut self) -> bool {
        if self.ch != 0x28 {
            return false;
        }
        let mut balance = 0;
        loop {
            if self.ch == 0x29 {
                balance -= 1;
            } else if self.ch == 0x28 {
                balance += 1;
            }
            self.next();
            if !(balance > 0 && self.ch != 0) {
                break;
            }
        }
        true
    }
}

pub(super) struct Scanner<'a> {
    reader: Reader<'a>,
    upcoming: Token,
}

impl<'a> Scanner<'a> {
    pub(super) fn new(text: &'a [u16]) -> Scanner<'a> {
        let mut s = Scanner { reader: Reader::new(text), upcoming: token(TAG_END, 0, -1) };
        s.upcoming = s.scan();
        s
    }
    pub(super) fn next(&mut self) -> Token {
        let result = self.upcoming;
        self.upcoming = self.scan();
        result
    }
    pub(super) fn peek(&self) -> Token {
        self.upcoming
    }
    pub(super) fn skip_symbol(&mut self, c: u8) -> bool {
        if self.upcoming.is_symbol(c) {
            self.upcoming = self.scan();
            true
        } else {
            false
        }
    }
    pub(super) fn scan(&mut self) -> Token {
        let r = &mut self.reader;
        let pre_pos = r.position();
        if r.ch == 0 {
            return token(TAG_END, 0, -1);
        }
        if r.is_digit() {
            let n = r.read_unsigned_numeral();
            let length = r.position() - pre_pos;
            return token(TAG_NUMBER, length, n);
        }
        let symbols = [b':', b'-', b'+', b'.', b')'];
        for &s in symbols.iter() {
            if r.skip(s as u32) {
                return token(TAG_SYMBOL, 1, s as i32);
            }
        }
        if r.is_alpha_or_above() && !is_white_space_char(r.ch) {
            let mut buffer = [0u32; 3];
            let length = r.read_word(&mut buffer);
            let index = lookup(&buffer, length);
            let (_, kind, value) = keyword(index);
            return token(kind, length, value);
        }
        if r.skip_white_space() {
            return token(TAG_WHITE_SPACE, r.position() - pre_pos, -1);
        }
        if r.skip_parentheses() {
            return token(TAG_UNKNOWN, 1, -1);
        }
        r.next();
        token(TAG_UNKNOWN, 1, -1)
    }
}

/// The milliseconds of a numeral: its first three digits, as the digits it had say (`.5` is 500, `.05` is 50, `.0005` is 0).
pub(super) fn read_milliseconds(t: Token) -> i32 {
    let mut number = t.value;
    let mut length = t.length;
    if length < 3 {
        if length == 1 {
            number *= 100;
        } else if length == 2 {
            number *= 10;
        }
    } else if length > 3 {
        if length > MAX_SIGNIFICANT_DIGITS {
            length = MAX_SIGNIFICANT_DIGITS;
        }
        let mut factor = 1;
        loop {
            factor *= 10;
            length -= 1;
            if length <= 3 {
                break;
            }
        }
        number /= factor;
    }
    number
}
