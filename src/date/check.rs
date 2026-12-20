// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT

//! The checks of `Date`: cases whose answers Node gave when they were written (under `TZ=UTC`), and `run_lines`, which
//! answers lines from standard input in the format of `tools/compare_date.py`, which compares them with Node on
//! hundreds of thousands.

use super::*;
use crate::number::to_string as number_text;

fn float_of_hex(h: &str) -> Option<f64> {
    u64::from_str_radix(h, 16).ok().map(f64::from_bits)
}

fn units_of(csv: &str) -> Vec<u16> {
    csv.split(',').filter(|x| !x.is_empty()).filter_map(|x| x.parse().ok()).collect()
}

fn floats_of(csv: &str) -> Option<Vec<f64>> {
    let mut out = Vec::new();
    for part in csv.split(',').filter(|x| !x.is_empty()) {
        out.push(float_of_hex(part)?);
    }
    Some(out)
}

/// The answer to one case (the operations of `tools/node_date.js`); `E` where the language throws.
pub fn answer(op: &str, a: &str, b: &str) -> String {
    let _ = b;
    match op {
        "parse" => return number_text(parse(&units_of(a))),
        "utc" | "local" => {
            return match floats_of(a) {
                Some(args) => number_text(date_utc(&args)),
                None => "E".to_string(),
            }
        }
        _ => {}
    }
    let t = match float_of_hex(a) {
        Some(t) => time_clip(t),
        None => return "E".to_string(),
    };
    match op {
        "iso" => to_iso_string(t).unwrap_or_else(|| "E".to_string()),
        "str" => to_string(t),
        "date" => to_date_string(t),
        "time" => to_time_string(t),
        "utcs" => to_utc_string(t),
        "fields" => match fields(t) {
            Some(f) => format!("{},{},{},{},{},{},{},{}", f.year, f.month, f.day, f.hour, f.minute, f.second, f.millisecond, f.weekday),
            None => "NaN".to_string(),
        },
        _ => "E".to_string(),
    }
}

/// Reads lines `op TAB a TAB b` from standard input and writes one answer for each.
pub fn run_lines() {
    use std::io::{BufRead, Write};
    let stdin = std::io::stdin();
    let mut out = std::io::BufWriter::new(std::io::stdout());
    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };
        let mut f = line.split('\t');
        let op = f.next().unwrap_or("");
        let a = f.next().unwrap_or("");
        let b = f.next().unwrap_or("");
        let _ = writeln!(out, "{}", answer(op, a, b));
    }
    let _ = out.flush();
}

/// The cases: (operation, a, b, the answer). A text for `parse` is written as itself here and made into units in
/// `all_pass`. Node gave every answer.
const CASES: &[(&str, &str, &str, &str)] = &[
    ("parse", "2022-03-01", "", "1646092800000"),
    ("parse", "2022-03-01T10:00", "", "1646128800000"),
    ("parse", "2022-03-01T10:00:00Z", "", "1646128800000"),
    ("parse", "2022-03-01T10:00:00.5Z", "", "1646128800500"),
    ("parse", "2022-03-01T10:00:00.123456789Z", "", "1646128800123"),
    ("parse", "2022-03-01T10:00:00+01:00", "", "1646125200000"),
    ("parse", "2022-03-01T10:00:00-0530", "", "1646148600000"),
    ("parse", "2022-03", "", "1646092800000"),
    ("parse", "2022", "", "1640995200000"),
    ("parse", "+002022-03-01", "", "1646092800000"),
    ("parse", "-000001-01-01", "", "-62198755200000"),
    ("parse", "-000000-01-01", "", "978307200000"),
    ("parse", "+275760-09-13T00:00:00Z", "", "8640000000000000"),
    ("parse", "+275760-09-13T00:00:00.001Z", "", "NaN"),
    ("parse", "-271821-04-20T00:00:00Z", "", "-8640000000000000"),
    ("parse", "-271821-04-19T23:59:59.999Z", "", "NaN"),
    ("parse", "2022-03-01T24:00:00", "", "1646179200000"),
    ("parse", "2022-03-01T24:00:01", "", "NaN"),
    ("parse", "2022-03-01T10:00:00z", "", "1646128800000"),
    ("parse", "2022-13-01", "", "NaN"),
    ("parse", "2022-02-30", "", "1646179200000"),
    ("parse", "2022-03-01 10:00:00", "", "1646128800000"),
    ("parse", "2022-03-01t10:00:00Z", "", "1646128800000"),
    ("parse", "2022-3-1", "", "1646092800000"),
    ("parse", "Tue, 01 Mar 2022 10:00:00 GMT", "", "1646128800000"),
    ("parse", "Tue Mar 01 2022 10:00:00 GMT+0100 (Central European Standard Time)", "", "1646125200000"),
    ("parse", "Tue Mar 01 2022", "", "1646092800000"),
    ("parse", "Mar 1, 2022", "", "1646092800000"),
    ("parse", "March 1, 2022 10:00 PM", "", "1646172000000"),
    ("parse", "1 March 2022", "", "1646092800000"),
    ("parse", "3/1/2022", "", "1646092800000"),
    ("parse", "03/01/22", "", "1646092800000"),
    ("parse", "3/1", "", "983404800000"),
    ("parse", "Mar 1", "", "983404800000"),
    ("parse", "2022/03/01", "", "1646092800000"),
    ("parse", "1/2/3", "", "1041465600000"),
    ("parse", "Mar-01-2022", "", "1646092800000"),
    ("parse", "01-Mar-2022", "", "1646092800000"),
    ("parse", "Mar 1 2022 10:00:00 AM EST", "", "1646146800000"),
    ("parse", "Mar 1 2022 12:30 AM", "", "1646094600000"),
    ("parse", "Mar 1 2022 12:30 PM", "", "1646137800000"),
    ("parse", "Mar 1 2022 13:30 PM", "", "NaN"),
    ("parse", "10:00 Mar 1 2022", "", "1646128800000"),
    ("parse", "Mar 1 2022 10:00:00 PST", "", "1646157600000"),
    ("parse", "Mar 1 2022 10:00 GMT+5", "", "1646110800000"),
    ("parse", "Mar 1 2022 10:00 UTC-0800", "", "1646157600000"),
    ("parse", "Mar 1 2022 10:00:00.250", "", "1646128800250"),
    ("parse", "Mar 1 2022 10:00:00 +0530", "", "1646109000000"),
    ("parse", "Mar 1 2022 10:00 -12345", "", "NaN"),
    ("parse", "Sept 1 2022", "", "1661990400000"),
    ("parse", "Septembre 1 2022", "", "1661990400000"),
    ("parse", "Marchxyz 1 2022", "", "1646092800000"),
    ("parse", "foo 1 Mar 2022", "", "1646092800000"),
    ("parse", "1 Mar 2022 foo", "", "NaN"),
    ("parse", "Mar 1 2022 (a comment)", "", "1646092800000"),
    ("parse", "Mar 1 2022 (a (nested) comment) 10:00", "", "1646128800000"),
    ("parse", "Mar 1 2022)", "", "NaN"),
    ("parse", "Mar 1 -2022", "", "NaN"),
    ("parse", "0", "", "946684800000"),
    ("parse", "1", "", "978307200000"),
    ("parse", "12", "", "1007164800000"),
    ("parse", "1999", "", "915148800000"),
    ("parse", "99", "", "915148800000"),
    ("parse", "100", "", "-59011459200000"),
    ("parse", "2000000", "", "NaN"),
    ("parse", "12:30", "", "NaN"),
    ("parse", "12:30:45", "", "NaN"),
    ("parse", "1:2:3.4", "", "NaN"),
    ("parse", "::", "", "NaN"),
    ("parse", "Z", "", "NaN"),
    ("parse", "T", "", "NaN"),
    ("parse", "", "", "NaN"),
    ("parse", " ", "", "NaN"),
    ("parse", "\u{a0}Mar 1 2022\u{a0}", "", "1646092800000"),
    ("parse", "Mar\u{a0}1\u{a0}2022", "", "1646092800000"),
    ("parse", "Mar 1 2022\u{0}junk", "", "1646092800000"),
    ("parse", "Mar 1 2022 10:00:00.9999999999", "", "1646128800999"),
    ("parse", "Mar 1 2022 10:00:00.0005", "", "1646128800000"),
    ("parse", "999999999999 Mar 1", "", "NaN"),
    ("parse", "Mar 1 2022 25:00", "", "NaN"),
    ("parse", "Mar 1 2022 24:00", "", "1646179200000"),
    ("parse", "Mar 1 2022 10:60", "", "1646128800000"),
    ("parse", "1 2 3 4", "", "NaN"),
    ("parse", "Jan 31 2022", "", "1643587200000"),
    ("parse", "Feb 29 2022", "", "1646092800000"),
    ("parse", "Feb 29 2020", "", "1582934400000"),
    ("parse", "Dec 31 275760", "", "NaN"),
    ("parse", "Sep 13 275760 00:00:00 GMT", "", "8640000000000000"),
    ("parse", "Sep 13 275760 00:00:01 GMT", "", "NaN"),
    ("parse", "Jan 1 -271821", "", "NaN"),
    ("parse", "Mon, 32 Jan 2022 00:00:00 GMT", "", "NaN"),
    ("iso", "0000000000000000", "", "1970-01-01T00:00:00.000Z"),
    ("str", "0000000000000000", "", "Thu Jan 01 1970 00:00:00 GMT+0000 (Coordinated Universal Time)"),
    ("date", "0000000000000000", "", "Thu Jan 01 1970"),
    ("time", "0000000000000000", "", "00:00:00 GMT+0000 (Coordinated Universal Time)"),
    ("utcs", "0000000000000000", "", "Thu, 01 Jan 1970 00:00:00 GMT"),
    ("fields", "0000000000000000", "", "1970,0,1,0,0,0,0,4"),
    ("iso", "bff0000000000000", "", "1969-12-31T23:59:59.999Z"),
    ("str", "bff0000000000000", "", "Wed Dec 31 1969 23:59:59 GMT+0000 (Coordinated Universal Time)"),
    ("date", "bff0000000000000", "", "Wed Dec 31 1969"),
    ("time", "bff0000000000000", "", "23:59:59 GMT+0000 (Coordinated Universal Time)"),
    ("utcs", "bff0000000000000", "", "Wed, 31 Dec 1969 23:59:59 GMT"),
    ("fields", "bff0000000000000", "", "1969,11,31,23,59,59,999,3"),
    ("iso", "4277f44ec2100000", "", "2022-03-01T10:00:00.000Z"),
    ("str", "4277f44ec2100000", "", "Tue Mar 01 2022 10:00:00 GMT+0000 (Coordinated Universal Time)"),
    ("date", "4277f44ec2100000", "", "Tue Mar 01 2022"),
    ("time", "4277f44ec2100000", "", "10:00:00 GMT+0000 (Coordinated Universal Time)"),
    ("utcs", "4277f44ec2100000", "", "Tue, 01 Mar 2022 10:00:00 GMT"),
    ("fields", "4277f44ec2100000", "", "2022,2,1,10,0,0,0,2"),
    ("iso", "426bb354dc000000", "", "2000-02-29T00:00:00.000Z"),
    ("str", "426bb354dc000000", "", "Tue Feb 29 2000 00:00:00 GMT+0000 (Coordinated Universal Time)"),
    ("date", "426bb354dc000000", "", "Tue Feb 29 2000"),
    ("time", "426bb354dc000000", "", "00:00:00 GMT+0000 (Coordinated Universal Time)"),
    ("utcs", "426bb354dc000000", "", "Tue, 29 Feb 2000 00:00:00 GMT"),
    ("fields", "426bb354dc000000", "", "2000,1,29,0,0,0,0,2"),
    ("iso", "426bb3f9a7800000", "", "2000-03-01T00:00:00.000Z"),
    ("str", "426bb3f9a7800000", "", "Wed Mar 01 2000 00:00:00 GMT+0000 (Coordinated Universal Time)"),
    ("date", "426bb3f9a7800000", "", "Wed Mar 01 2000"),
    ("time", "426bb3f9a7800000", "", "00:00:00 GMT+0000 (Coordinated Universal Time)"),
    ("utcs", "426bb3f9a7800000", "", "Wed, 01 Mar 2000 00:00:00 GMT"),
    ("fields", "426bb3f9a7800000", "", "2000,2,1,0,0,0,0,3"),
    ("iso", "c2cc453782300000", "", "0000-01-01T00:00:00.000Z"),
    ("str", "c2cc453782300000", "", "Sat Jan 01 0000 00:00:00 GMT+0000 (Coordinated Universal Time)"),
    ("date", "c2cc453782300000", "", "Sat Jan 01 0000"),
    ("time", "c2cc453782300000", "", "00:00:00 GMT+0000 (Coordinated Universal Time)"),
    ("utcs", "c2cc453782300000", "", "Sat, 01 Jan 0000 00:00:00 GMT"),
    ("fields", "c2cc453782300000", "", "0,0,1,0,0,0,0,6"),
    ("iso", "c2cc48e35ac60000", "", "-000001-01-01T00:00:00.000Z"),
    ("str", "c2cc48e35ac60000", "", "Fri Jan 01 -0001 00:00:00 GMT+0000 (Coordinated Universal Time)"),
    ("date", "c2cc48e35ac60000", "", "Fri Jan 01 -0001"),
    ("time", "c2cc48e35ac60000", "", "00:00:00 GMT+0000 (Coordinated Universal Time)"),
    ("utcs", "c2cc48e35ac60000", "", "Fri, 01 Jan -0001 00:00:00 GMT"),
    ("fields", "c2cc48e35ac60000", "", "-1,0,1,0,0,0,0,5"),
    ("iso", "c2cc4189166c0000", "", "0001-01-01T00:00:00.000Z"),
    ("str", "c2cc4189166c0000", "", "Mon Jan 01 0001 00:00:00 GMT+0000 (Coordinated Universal Time)"),
    ("date", "c2cc4189166c0000", "", "Mon Jan 01 0001"),
    ("time", "c2cc4189166c0000", "", "00:00:00 GMT+0000 (Coordinated Universal Time)"),
    ("utcs", "c2cc4189166c0000", "", "Mon, 01 Jan 0001 00:00:00 GMT"),
    ("fields", "c2cc4189166c0000", "", "1,0,1,0,0,0,0,1"),
    ("iso", "42eccefa43fb7fe0", "", "9999-12-31T23:59:59.999Z"),
    ("str", "42eccefa43fb7fe0", "", "Fri Dec 31 9999 23:59:59 GMT+0000 (Coordinated Universal Time)"),
    ("date", "42eccefa43fb7fe0", "", "Fri Dec 31 9999"),
    ("time", "42eccefa43fb7fe0", "", "23:59:59 GMT+0000 (Coordinated Universal Time)"),
    ("utcs", "42eccefa43fb7fe0", "", "Fri, 31 Dec 9999 23:59:59 GMT"),
    ("fields", "42eccefa43fb7fe0", "", "9999,11,31,23,59,59,999,5"),
    ("iso", "42eccefa43fb8000", "", "+010000-01-01T00:00:00.000Z"),
    ("str", "42eccefa43fb8000", "", "Sat Jan 01 10000 00:00:00 GMT+0000 (Coordinated Universal Time)"),
    ("date", "42eccefa43fb8000", "", "Sat Jan 01 10000"),
    ("time", "42eccefa43fb8000", "", "00:00:00 GMT+0000 (Coordinated Universal Time)"),
    ("utcs", "42eccefa43fb8000", "", "Sat, 01 Jan 10000 00:00:00 GMT"),
    ("fields", "42eccefa43fb8000", "", "10000,0,1,0,0,0,0,6"),
    ("iso", "433eb208c2dc0000", "", "+275760-09-13T00:00:00.000Z"),
    ("str", "433eb208c2dc0000", "", "Sat Sep 13 275760 00:00:00 GMT+0000 (Coordinated Universal Time)"),
    ("date", "433eb208c2dc0000", "", "Sat Sep 13 275760"),
    ("time", "433eb208c2dc0000", "", "00:00:00 GMT+0000 (Coordinated Universal Time)"),
    ("utcs", "433eb208c2dc0000", "", "Sat, 13 Sep 275760 00:00:00 GMT"),
    ("fields", "433eb208c2dc0000", "", "275760,8,13,0,0,0,0,6"),
    ("iso", "c33eb208c2dc0000", "", "-271821-04-20T00:00:00.000Z"),
    ("str", "c33eb208c2dc0000", "", "Tue Apr 20 -271821 00:00:00 GMT+0000 (Coordinated Universal Time)"),
    ("date", "c33eb208c2dc0000", "", "Tue Apr 20 -271821"),
    ("time", "c33eb208c2dc0000", "", "00:00:00 GMT+0000 (Coordinated Universal Time)"),
    ("utcs", "c33eb208c2dc0000", "", "Tue, 20 Apr -271821 00:00:00 GMT"),
    ("fields", "c33eb208c2dc0000", "", "-271821,3,20,0,0,0,0,2"),
    ("iso", "433eb208c2dc0001", "", "E"),
    ("str", "433eb208c2dc0001", "", "Invalid Date"),
    ("date", "433eb208c2dc0001", "", "Invalid Date"),
    ("time", "433eb208c2dc0001", "", "Invalid Date"),
    ("utcs", "433eb208c2dc0001", "", "Invalid Date"),
    ("fields", "433eb208c2dc0001", "", "NaN"),
    ("iso", "7ff8000000000000", "", "E"),
    ("str", "7ff8000000000000", "", "Invalid Date"),
    ("date", "7ff8000000000000", "", "Invalid Date"),
    ("time", "7ff8000000000000", "", "Invalid Date"),
    ("utcs", "7ff8000000000000", "", "Invalid Date"),
    ("fields", "7ff8000000000000", "", "NaN"),
    ("iso", "8000000000000000", "", "1970-01-01T00:00:00.000Z"),
    ("str", "8000000000000000", "", "Thu Jan 01 1970 00:00:00 GMT+0000 (Coordinated Universal Time)"),
    ("date", "8000000000000000", "", "Thu Jan 01 1970"),
    ("time", "8000000000000000", "", "00:00:00 GMT+0000 (Coordinated Universal Time)"),
    ("utcs", "8000000000000000", "", "Thu, 01 Jan 1970 00:00:00 GMT"),
    ("fields", "8000000000000000", "", "1970,0,1,0,0,0,0,4"),
    ("iso", "426d1a94a2000000", "", "2001-09-09T01:46:40.000Z"),
    ("str", "426d1a94a2000000", "", "Sun Sep 09 2001 01:46:40 GMT+0000 (Coordinated Universal Time)"),
    ("date", "426d1a94a2000000", "", "Sun Sep 09 2001"),
    ("time", "426d1a94a2000000", "", "01:46:40 GMT+0000 (Coordinated Universal Time)"),
    ("utcs", "426d1a94a2000000", "", "Sun, 09 Sep 2001 01:46:40 GMT"),
    ("fields", "426d1a94a2000000", "", "2001,8,9,1,46,40,0,0"),
    ("iso", "c26d1a94a2000000", "", "1938-04-24T22:13:20.000Z"),
    ("str", "c26d1a94a2000000", "", "Sun Apr 24 1938 22:13:20 GMT+0000 (Coordinated Universal Time)"),
    ("date", "c26d1a94a2000000", "", "Sun Apr 24 1938"),
    ("time", "c26d1a94a2000000", "", "22:13:20 GMT+0000 (Coordinated Universal Time)"),
    ("utcs", "c26d1a94a2000000", "", "Sun, 24 Apr 1938 22:13:20 GMT"),
    ("fields", "c26d1a94a2000000", "", "1938,3,24,22,13,20,0,0"),
    ("iso", "4277f44ec217b000", "", "2022-03-01T10:00:00.123Z"),
    ("str", "4277f44ec217b000", "", "Tue Mar 01 2022 10:00:00 GMT+0000 (Coordinated Universal Time)"),
    ("date", "4277f44ec217b000", "", "Tue Mar 01 2022"),
    ("time", "4277f44ec217b000", "", "10:00:00 GMT+0000 (Coordinated Universal Time)"),
    ("utcs", "4277f44ec217b000", "", "Tue, 01 Mar 2022 10:00:00 GMT"),
    ("fields", "4277f44ec217b000", "", "2022,2,1,10,0,0,123,2"),
    ("iso", "c280128ff1200000", "", "1900-01-01T00:00:00.000Z"),
    ("str", "c280128ff1200000", "", "Mon Jan 01 1900 00:00:00 GMT+0000 (Coordinated Universal Time)"),
    ("date", "c280128ff1200000", "", "Mon Jan 01 1900"),
    ("time", "c280128ff1200000", "", "00:00:00 GMT+0000 (Coordinated Universal Time)"),
    ("utcs", "c280128ff1200000", "", "Mon, 01 Jan 1900 00:00:00 GMT"),
    ("fields", "c280128ff1200000", "", "1900,0,1,0,0,0,0,1"),
    ("iso", "c2d6bcc41e900000", "", "-001199-02-15T14:13:20.000Z"),
    ("str", "c2d6bcc41e900000", "", "Thu Feb 15 -1199 14:13:20 GMT+0000 (Coordinated Universal Time)"),
    ("date", "c2d6bcc41e900000", "", "Thu Feb 15 -1199"),
    ("time", "c2d6bcc41e900000", "", "14:13:20 GMT+0000 (Coordinated Universal Time)"),
    ("utcs", "c2d6bcc41e900000", "", "Thu, 15 Feb -1199 14:13:20 GMT"),
    ("fields", "c2d6bcc41e900000", "", "-1199,1,15,14,13,20,0,4"),
    ("utc", "", "", "NaN"),
    ("utc", "409f980000000000", "", "1640995200000"),
    ("utc", "409f980000000000,4000000000000000", "", "1646092800000"),
    ("utc", "409f980000000000,4000000000000000,3ff0000000000000,4024000000000000,0000000000000000,0000000000000000,0000000000000000", "", "1646128800000"),
    ("utc", "4058c00000000000", "", "915148800000"),
    ("utc", "0000000000000000", "", "-2208988800000"),
    ("utc", "4059000000000000", "", "-59011459200000"),
    ("utc", "4058f9999999999a,0000000000000000", "", "915148800000"),
    ("utc", "bff0000000000000", "", "-62198755200000"),
    ("utc", "409ec80000000000,0000000000000000,3ff0000000000000,0000000000000000,0000000000000000,0000000000000000,bff0000000000000", "", "-1"),
    ("utc", "409f980000000000,4028000000000000", "", "1672531200000"),
    ("utc", "409f980000000000,bff0000000000000", "", "1638316800000"),
    ("utc", "409f980000000000,0000000000000000,0000000000000000", "", "1640908800000"),
    ("utc", "409f980000000000,0000000000000000,4040000000000000", "", "1643673600000"),
    ("utc", "4110d4c000000000,4020000000000000,402a000000000000", "", "8640000000000000"),
    ("utc", "4110d4c000000000,4020000000000000,402c000000000000", "", "NaN"),
    ("utc", "7ff8000000000000", "", "NaN"),
    ("utc", "409f980000000000,7ff8000000000000", "", "NaN"),
    ("utc", "409f980000000000,3ff8000000000000,3ff8000000000000,3ff8000000000000,3ff8000000000000,3ff8000000000000,3ff8000000000000", "", "1643677261001"),
    ("utc", "412e848000000000,0000000000000000", "", "NaN"),
    ("utc", "412e848200000000,0000000000000000", "", "NaN"),
    ("utc", "c12e848000000000,0000000000000000", "", "NaN"),
    ("utc", "409f3c0000000000,c15ab3f000000000,41cdcd6500000000", "", "NaN"),
    ("utc", "409f980000000000,0000000000000000,3ff0000000000000,4038000000000000", "", "1641081600000"),
    ("utc", "409f980000000000,0000000000000000,3ff0000000000000,0000000000000000,0000000000000000,0000000000000000,43abc16d674ec800", "", "NaN"),
    ("utc", "409db00000000000,3ff0000000000000,403d000000000000", "", "-2203891200000"),
    ("utc", "40a0680000000000,3ff0000000000000,403d000000000000", "", "4107542400000"),
    ("utc", "409f400000000000,3ff0000000000000,403d000000000000", "", "951782400000"),
    ("utc", "4099000000000000,3ff0000000000000,403d000000000000", "", "-11670998400000"),
    ("utc", "409c200000000000,4000000000000000,0000000000000000", "", "-5359651200000"),
    ("utc", "c059000000000000,3ff0000000000000,403d000000000000", "", "-65317795200000"),
    ("utc", "4069000000000000,3ff0000000000000,403d000000000000", "", "-55850688000000"),
    ("utc", "4079000000000000,3ff0000000000000,403d000000000000", "", "-49539340800000"),
];

fn units(s: &str) -> String {
    let parts: Vec<String> = s.encode_utf16().map(|u| u.to_string()).collect();
    parts.join(",")
}

/// The cases above.
pub fn all_pass() -> bool {
    let mut ok = true;
    for (op, a, b, want) in CASES {
        let input = if *op == "parse" { units(a) } else { a.to_string() };
        let got = answer(op, &input, b);
        if got != *want {
            eprintln!("date {} {:?} {:?}: wanted {:?}, got {:?}", op, a, b, want, got);
            ok = false;
        }
    }
    ok
}
