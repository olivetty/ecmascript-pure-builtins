// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT

//! The checks of BigInt: cases whose answers Node gave when they were written (the table below), and `run_lines`, which
//! answers lines from standard input in the format of `tools/compare_bigint.py`, which compares the numbers with Node
//! on thousands of them.

use super::*;

fn units(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

/// The number written in decimal, with a sign.
fn dec(s: &str) -> Option<BigInt> {
    match BigInt::parse_units(&units(s)) {
        Ok(Some(v)) => Some(v),
        _ => None,
    }
}

/// Float bits written in 16 hexadecimal digits.
fn float_of_hex(h: &str) -> Option<f64> {
    u64::from_str_radix(h, 16).ok().map(f64::from_bits)
}

fn text(r: BigResult) -> String {
    match r {
        Ok(v) => v.to_string_radix(10),
        Err(_) => "E".to_string(),
    }
}

fn order(o: Ordering) -> &'static str {
    match o {
        Ordering::Less => "-1",
        Ordering::Equal => "0",
        Ordering::Greater => "1",
    }
}

/// The answer to one case: a decimal string, `E` for an operation that throws, `S` for a string that is no BigInt, `U`
/// for a comparison with NaN. The operations are those of `tools/node_bigint.js`.
pub fn answer(op: &str, a: &str, b: &str) -> String {
    if op == "parse" {
        let u: Vec<u16> = a.split(',').filter(|x| !x.is_empty()).filter_map(|x| x.parse().ok()).collect();
        return match BigInt::parse_units(&u) {
            Ok(Some(v)) => v.to_string_radix(10),
            Ok(None) => "S".to_string(),
            Err(_) => "E".to_string(),
        };
    }
    if op == "fromnum" {
        return match float_of_hex(a).and_then(BigInt::from_f64) {
            Some(v) => v.to_string_radix(10),
            None => "E".to_string(),
        };
    }
    let x = match dec(a) {
        Some(v) => v,
        None => return "E".to_string(),
    };
    let y = if matches!(op, "not" | "neg" | "tonum") || op == "cmpnum" { BigInt::zero() } else { dec(b).unwrap_or_else(BigInt::zero) };
    match op {
        "add" => text(x.add(&y)),
        "sub" => text(x.sub(&y)),
        "mul" => text(x.mul(&y)),
        "div" => text(x.div(&y)),
        "rem" => text(x.rem(&y)),
        "pow" => text(x.pow(&y)),
        "shl" => text(x.shl(&y)),
        "shr" => text(x.shr(&y)),
        "and" => text(x.bitand(&y)),
        "or" => text(x.bitor(&y)),
        "xor" => text(x.bitxor(&y)),
        "not" => text(x.not()),
        "neg" => text(Ok(x.neg())),
        "cmp" => order(x.cmp(&y)).to_string(),
        "cmpnum" => match float_of_hex(b).and_then(|f| x.cmp_f64(f)) {
            Some(o) => order(o).to_string(),
            None => "U".to_string(),
        },
        "tonum" => format!("{:016x}", x.to_f64().to_bits()),
        "tostr" => match b.parse::<u32>() {
            Ok(r) if (2..=36).contains(&r) => x.to_string_radix(r),
            _ => "E".to_string(),
        },
        "asint" | "asuint" => match b.parse::<u64>() {
            Ok(bits) => text(if op == "asint" { x.as_int_n(bits) } else { x.as_uint_n(bits) }),
            Err(_) => "E".to_string(),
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

/// The cases: (operation, a, b, the answer). Node gave every answer.
const CASES: &[(&str, &str, &str, &str)] = &[
    ("add", "1", "2", "3"),
    ("add", "18446744073709551615", "1", "18446744073709551616"),
    ("add", "-18446744073709551616", "1", "-18446744073709551615"),
    ("sub", "0", "1", "-1"),
    ("sub", "340282366920938463463374607431768211456", "1", "340282366920938463463374607431768211455"),
    ("mul", "18446744073709551616", "18446744073709551616", "340282366920938463463374607431768211456"),
    ("mul", "-3", "0", "0"),
    ("mul", "123456789012345678901234567890", "-987654321098765432109876543210", "-121932631137021795226185032733622923332237463801111263526900"),
    ("div", "-7", "2", "-3"),
    ("div", "7", "-2", "-3"),
    ("rem", "-7", "2", "-1"),
    ("rem", "7", "-2", "1"),
    ("div", "1", "0", "E"),
    ("rem", "1", "0", "E"),
    ("div", "340282366920938463463374607431768211457", "18446744073709551617", "18446744073709551615"),
    ("div", "115792089237316195423570985008687907853269984665640564039457584007913129639935", "340282366920938463463374607431768211455", "340282366920938463463374607431768211457"),
    ("rem", "115792089237316195423570985008687907853269984665640564039457584007913129639935", "340282366920938463463374607431768211457", "0"),
    ("pow", "2", "100", "1267650600228229401496703205376"),
    ("pow", "0", "0", "1"),
    ("pow", "0", "5", "0"),
    ("pow", "2", "-1", "E"),
    ("pow", "-1", "1000000001", "-1"),
    ("pow", "-2", "63", "-9223372036854775808"),
    ("pow", "10", "30", "1000000000000000000000000000000"),
    ("shl", "1", "64", "18446744073709551616"),
    ("shl", "-1", "200", "-1606938044258990275541962092341162602522202993782792835301376"),
    ("shr", "-1", "100", "-1"),
    ("shr", "-5", "1", "-3"),
    ("shr", "5", "-1", "10"),
    ("shl", "5", "-1", "2"),
    ("shr", "-18446744073709551616", "64", "-1"),
    ("shr", "-18446744073709551617", "64", "-2"),
    ("and", "-1", "255", "255"),
    ("and", "-256", "-255", "-256"),
    ("or", "-256", "255", "-1"),
    ("or", "18446744073709551616", "1", "18446744073709551617"),
    ("xor", "-1", "0", "-1"),
    ("xor", "-18446744073709551616", "18446744073709551615", "-1"),
    ("not", "5", "", "-6"),
    ("not", "-1", "", "0"),
    ("neg", "0", "", "0"),
    ("neg", "-9223372036854775808", "", "9223372036854775808"),
    ("cmp", "1", "2", "-1"),
    ("cmp", "-1", "-2", "1"),
    ("cmp", "0", "0", "0"),
    ("cmp", "18446744073709551616", "18446744073709551615", "1"),
    ("tostr", "255", "16", "ff"),
    ("tostr", "-255", "2", "-11111111"),
    ("tostr", "340282366920938463463374607431768211456", "10", "340282366920938463463374607431768211456"),
    ("tostr", "340282366920938463463374607431768211456", "36", "f5lxx1zz5pnorynqglhzmsp34"),
    ("tostr", "0", "7", "0"),
    ("tostr", "100000000000000000000", "10", "100000000000000000000"),
    ("tostr", "4294967296", "2", "100000000000000000000000000000000"),
    ("asint", "255", "8", "-1"),
    ("asint", "-129", "8", "127"),
    ("asint", "-128", "8", "-128"),
    ("asint", "128", "8", "-128"),
    ("asuint", "-1", "8", "255"),
    ("asuint", "-1", "64", "18446744073709551615"),
    ("asuint", "-1", "65", "36893488147419103231"),
    ("asuint", "5", "0", "0"),
    ("asint", "18446744073709551615", "64", "-1"),
    ("asint", "9223372036854775808", "64", "-9223372036854775808"),
    ("tonum", "9007199254740993", "", "4340000000000000"),
    ("tonum", "9007199254740995", "", "4340000000000002"),
    ("tonum", "-9007199254740993", "", "c340000000000000"),
    ("tonum", "179769313486231580793728971405303415079934132710037826936173778980444968292764750946649017977587207096330286416692887910946555547851940402630657488671505820681908902000708383676273854845817711531764475730270069855571366959622842914819860834936475292719074168444365510704342711559699508093042880177904174497791", "", "7fefffffffffffff"),
    ("tonum", "179769313486231590772930519078902473361797697894230657273430081157732675805500963132708477322407536021120113879871393357658789768814416622492847430639474124377767893424865485276302219601246094119453082952085005768838150682342462881473913110540827237163350510684586298239947245938479716304835356329624224137216", "", "7ff0000000000000"),
    ("cmpnum", "9007199254740993", "4340000000000000", "1"),
    ("cmpnum", "-1", "bff0000000000000", "0"),
    ("cmpnum", "1", "7ff0000000000000", "-1"),
    ("cmpnum", "1", "7ff8000000000000", "U"),
    ("cmpnum", "0", "8000000000000000", "0"),
    ("cmpnum", "3", "4008000000000000", "0"),
    ("cmpnum", "3", "4008000000000001", "-1"),
    ("fromnum", "4340000000000000", "", "9007199254740992"),
    ("fromnum", "3ff8000000000000", "", "E"),
    ("fromnum", "7ff0000000000000", "", "E"),
    ("fromnum", "8000000000000000", "", "0"),
    ("fromnum", "43e0000000000000", "", "9223372036854775808"),
    ("div", "680564733841876926926749214863536422913", "340282366920938463463374607431768211457", "1"),
    ("rem", "680564733841876926926749214863536422913", "340282366920938463463374607431768211457", "340282366920938463463374607431768211456"),
    ("div", "6277101735386680763835789423207666416102355444464034512896", "340282366920938463463374607431768211457", "18446744073709551615"),
    ("rem", "6277101735386680763835789423207666416102355444464034512896", "340282366920938463463374607431768211457", "340282366920938463444927863358058659841"),
    ("div", "12554203470773361527671578846415332832204710888928069025793", "340282366920938463463374607431768211457", "36893488147419103231"),
    ("rem", "12554203470773361527671578846415332832204710888928069025793", "340282366920938463463374607431768211457", "340282366920938463426481119284349108226"),
];

/// The cases above, the bounds, and the identities that hold for any numbers.
pub fn all_pass() -> bool {
    let mut ok = true;
    for (op, a, b, want) in CASES {
        let got = answer(op, a, b);
        if got != *want {
            eprintln!("bigint {} {} {}: wanted {:?}, got {:?}", op, a, b, want, got);
            ok = false;
        }
    }
    // Text that is a BigInt and text that is not (Node: BigInt("...") and its SyntaxError).
    let parsed: &[(&str, &str)] = &[
        ("", "0"),
        ("  12  ", "12"),
        ("-12", "-12"),
        ("+12", "12"),
        ("0x1F", "31"),
        ("0b101", "5"),
        ("0o17", "15"),
        ("-0x1", "S"),
        ("1n", "S"),
        ("1.5", "S"),
        ("1e3", "S"),
        ("1_000", "S"),
        ("0x", "S"),
        ("-", "S"),
        ("\u{3000}7\u{feff}", "7"),
        ("١", "S"),
    ];
    for (t, want) in parsed {
        let u: Vec<String> = t.encode_utf16().map(|x| x.to_string()).collect();
        let got = answer("parse", &u.join(","), "");
        if got != *want {
            eprintln!("bigint parse {:?}: wanted {:?}, got {:?}", t, want, got);
            ok = false;
        }
    }
    // The bounds: past MAX_BITS an operation refuses, and does not allocate it first.
    let big = BigInt::from_u64(1).shl(&BigInt::from_u64(MAX_BITS as u64 - 1)).unwrap_or_else(|_| BigInt::zero());
    if big.bit_len() != MAX_BITS {
        eprintln!("bigint 2^(MAX_BITS-1) has {} bits", big.bit_len());
        ok = false;
    }
    let refused = [
        big.mul(&BigInt::from_u64(2)),
        big.add(&big),
        BigInt::from_u64(2).pow(&BigInt::from_u64(MAX_BITS as u64)),
        BigInt::from_u64(3).pow(&BigInt::from_u64(1 << 40)),
        BigInt::from_u64(1).shl(&BigInt::from_u64(1 << 40)),
    ];
    for r in refused {
        if r != Err(BigError::TooBig) {
            eprintln!("bigint: an operation past MAX_BITS was not refused");
            ok = false;
        }
    }
    // The same number written out and read back in each base, for a number of 1,000 bits.
    let mut n = BigInt::from_u64(1);
    for i in 0..50u64 {
        n = n.mul(&BigInt::from_u64(0x9E37_79B9_7F4A_7C15 ^ i)).unwrap_or_else(|_| BigInt::zero());
    }
    for radix in 2..=36u32 {
        let t = n.to_string_radix(radix);
        match BigInt::parse_digits(t.as_bytes(), radix) {
            Ok(Some(back)) if back == n => {}
            _ => {
                eprintln!("bigint: a number written in base {} was not read back", radix);
                ok = false;
            }
        }
    }
    // (a / b) * b + (a % b) is a, for long divisors (Knuth's step that adds the divisor back is rare: this finds it).
    let mut a = n.clone();
    for i in 1..40u64 {
        let b = BigInt::from_u64(u64::MAX - i).mul(&BigInt::from_u64(u64::MAX / 3 + i)).unwrap_or_else(|_| BigInt::zero());
        let b = b.add(&BigInt::from_u64(i)).unwrap_or_else(|_| BigInt::zero());
        let q = a.div(&b).unwrap_or_else(|_| BigInt::zero());
        let r = a.rem(&b).unwrap_or_else(|_| BigInt::zero());
        let back = q.mul(&b).and_then(|p| p.add(&r)).unwrap_or_else(|_| BigInt::zero());
        if back != a || r.cmp(&b) != Ordering::Less {
            eprintln!("bigint: a long division failed at {}", i);
            ok = false;
        }
        a = a.add(&BigInt::from_u64(0xFFFF_FFFF_FFFF)).unwrap_or_else(|_| BigInt::zero());
    }
    ok
}
