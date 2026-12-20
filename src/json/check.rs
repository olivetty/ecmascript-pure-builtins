// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT

//! The checks of JSON: cases whose answers Node gave when they were written, and `run_lines`, which answers lines from
//! standard input in the format of `tools/compare_json.py`, which compares them with Node on hundreds of thousands
//! of texts.

use super::*;

fn units_of(csv: &str) -> Vec<u16> {
    csv.split(',').filter(|x| !x.is_empty()).filter_map(|x| x.parse().ok()).collect()
}

fn csv_of(units: &[u16]) -> String {
    let parts: Vec<String> = units.iter().map(|u| u.to_string()).collect();
    parts.join(",")
}

/// The answer to one case: the units of the result as numbers separated by commas, or `E`.
pub fn answer(op: &str, a: &str, b: &str) -> String {
    let text = units_of(a);
    match op {
        "parse" => match parse(&text) {
            Ok(v) => csv_of(&stringify(&v, &units_of(b))),
            Err(_) => "E".to_string(),
        },
        "quote" => csv_of(&quote(&text)),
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

/// The cases: (operation, a, b, the answer), the text and the gap as a person writes them: the cases are made into
/// units here. Node gave every answer.
const CASES: &[(&str, &str, &str, &str)] = &[
    ("parse", "null", "", "null"),
    ("parse", "null", "  ", "null"),
    ("parse", "true", "", "true"),
    ("parse", "true", "  ", "true"),
    ("parse", " false ", "", "false"),
    ("parse", " false ", "  ", "false"),
    ("parse", "0", "", "0"),
    ("parse", "0", "  ", "0"),
    ("parse", "-0", "", "0"),
    ("parse", "-0", "  ", "0"),
    ("parse", "1e999", "", "null"),
    ("parse", "1e999", "  ", "null"),
    ("parse", "-1e999", "", "null"),
    ("parse", "-1e999", "  ", "null"),
    ("parse", "1E2", "", "100"),
    ("parse", "1E2", "  ", "100"),
    ("parse", "1.5e-7", "", "1.5e-7"),
    ("parse", "1.5e-7", "  ", "1.5e-7"),
    ("parse", "0.1", "", "0.1"),
    ("parse", "0.1", "  ", "0.1"),
    ("parse", "123456789012345678901234567890", "", "1.2345678901234568e+29"),
    ("parse", "123456789012345678901234567890", "  ", "1.2345678901234568e+29"),
    ("parse", "\"a\"", "", "\"a\""),
    ("parse", "\"a\"", "  ", "\"a\""),
    ("parse", "\"\"", "", "\"\""),
    ("parse", "\"\"", "  ", "\"\""),
    ("parse", "\"\\ud800\"", "", "\"\\ud800\""),
    ("parse", "\"\\ud800\"", "  ", "\"\\ud800\""),
    ("parse", "\"\\udc00\\ud800\"", "", "\"\\udc00\\ud800\""),
    ("parse", "\"\\udc00\\ud800\"", "  ", "\"\\udc00\\ud800\""),
    ("parse", "\"\\/\\b\\f\\n\\r\\t\\\"\\\\\"", "", "\"/\\b\\f\\n\\r\\t\\\"\\\\\""),
    ("parse", "\"\\/\\b\\f\\n\\r\\t\\\"\\\\\"", "  ", "\"/\\b\\f\\n\\r\\t\\\"\\\\\""),
    ("parse", "[]", "", "[]"),
    ("parse", "[]", "  ", "[]"),
    ("parse", "{}", "", "{}"),
    ("parse", "{}", "  ", "{}"),
    ("parse", "[1,2,3]", "", "[1,2,3]"),
    ("parse", "[1,2,3]", "  ", "[\n  1,\n  2,\n  3\n]"),
    ("parse", "[[],[[]],{}]", "", "[[],[[]],{}]"),
    ("parse", "[[],[[]],{}]", "  ", "[\n  [],\n  [\n    []\n  ],\n  {}\n]"),
    ("parse", "{\"a\":1,\"b\":[true,null],\"c\":{\"d\":\"e\"}}", "", "{\"a\":1,\"b\":[true,null],\"c\":{\"d\":\"e\"}}"),
    ("parse", "{\"a\":1,\"b\":[true,null],\"c\":{\"d\":\"e\"}}", "  ", "{\n  \"a\": 1,\n  \"b\": [\n    true,\n    null\n  ],\n  \"c\": {\n    \"d\": \"e\"\n  }\n}"),
    ("parse", "{\"b\":1,\"2\":2,\"1\":3,\"a\":4}", "", "{\"1\":3,\"2\":2,\"b\":1,\"a\":4}"),
    ("parse", "{\"b\":1,\"2\":2,\"1\":3,\"a\":4}", "  ", "{\n  \"1\": 3,\n  \"2\": 2,\n  \"b\": 1,\n  \"a\": 4\n}"),
    ("parse", "{\"a\":1,\"b\":2,\"a\":3}", "", "{\"a\":3,\"b\":2}"),
    ("parse", "{\"a\":1,\"b\":2,\"a\":3}", "  ", "{\n  \"a\": 3,\n  \"b\": 2\n}"),
    ("parse", "{\"__proto__\":1}", "", "{\"__proto__\":1}"),
    ("parse", "{\"__proto__\":1}", "  ", "{\n  \"__proto__\": 1\n}"),
    ("parse", "{\"4294967294\":1,\"4294967295\":2,\"01\":3,\"0\":4}", "", "{\"0\":4,\"4294967294\":1,\"4294967295\":2,\"01\":3}"),
    ("parse", "[1,\n  2 ,\t3\r]", "", "[1,2,3]"),
    ("parse", "[1,\n  2 ,\t3\r]", "  ", "[\n  1,\n  2,\n  3\n]"),
    ("parse", " \t\r\n[ ]\n", "", "[]"),
    ("parse", " \t\r\n[ ]\n", "  ", "[]"),
    ("parse", "{\"\":0}", "", "{\"\":0}"),
    ("parse", "{\"\":0}", "  ", "{\n  \"\": 0\n}"),
    ("parse", "[0.1,0.2,0.30000000000000004,5e-324,1.7976931348623157e308]", "", "[0.1,0.2,0.30000000000000004,5e-324,1.7976931348623157e+308]"),
    ("parse", "{\"a\":{\"a\":{\"a\":{\"a\":{}}}}}", "", "{\"a\":{\"a\":{\"a\":{\"a\":{}}}}}"),
    ("parse", "{\"a\":{\"a\":{\"a\":{\"a\":{}}}}}", "  ", "{\n  \"a\": {\n    \"a\": {\n      \"a\": {\n        \"a\": {}\n      }\n    }\n  }\n}"),
    ("parse", "", "", "E"),
    ("parse", "", "  ", "E"),
    ("parse", "[", "", "E"),
    ("parse", "[", "  ", "E"),
    ("parse", "]", "", "E"),
    ("parse", "]", "  ", "E"),
    ("parse", "[1,]", "", "E"),
    ("parse", "[1,]", "  ", "E"),
    ("parse", "[,1]", "", "E"),
    ("parse", "[,1]", "  ", "E"),
    ("parse", "{\"a\":1,}", "", "E"),
    ("parse", "{\"a\":1,}", "  ", "E"),
    ("parse", "{,}", "", "E"),
    ("parse", "{,}", "  ", "E"),
    ("parse", "{\"a\"}", "", "E"),
    ("parse", "{\"a\"}", "  ", "E"),
    ("parse", "{\"a\":}", "", "E"),
    ("parse", "{\"a\":}", "  ", "E"),
    ("parse", "{a:1}", "", "E"),
    ("parse", "{a:1}", "  ", "E"),
    ("parse", "{'a':1}", "", "E"),
    ("parse", "{'a':1}", "  ", "E"),
    ("parse", "[1 2]", "", "E"),
    ("parse", "[1 2]", "  ", "E"),
    ("parse", "01", "", "E"),
    ("parse", "01", "  ", "E"),
    ("parse", "1.", "", "E"),
    ("parse", "1.", "  ", "E"),
    ("parse", ".5", "", "E"),
    ("parse", ".5", "  ", "E"),
    ("parse", "-", "", "E"),
    ("parse", "-", "  ", "E"),
    ("parse", "+1", "", "E"),
    ("parse", "+1", "  ", "E"),
    ("parse", "1e", "", "E"),
    ("parse", "1e", "  ", "E"),
    ("parse", "1e+", "", "E"),
    ("parse", "1e+", "  ", "E"),
    ("parse", "0x10", "", "E"),
    ("parse", "0x10", "  ", "E"),
    ("parse", "NaN", "", "E"),
    ("parse", "NaN", "  ", "E"),
    ("parse", "Infinity", "", "E"),
    ("parse", "Infinity", "  ", "E"),
    ("parse", "undefined", "", "E"),
    ("parse", "undefined", "  ", "E"),
    ("parse", "nul", "", "E"),
    ("parse", "nul", "  ", "E"),
    ("parse", "trUe", "", "E"),
    ("parse", "trUe", "  ", "E"),
    ("parse", "\"abc", "", "E"),
    ("parse", "\"abc", "  ", "E"),
    ("parse", "\"a\nb\"", "", "E"),
    ("parse", "\"a\nb\"", "  ", "E"),
    ("parse", "\"\\x41\"", "", "E"),
    ("parse", "\"\\x41\"", "  ", "E"),
    ("parse", "\"\\u12\"", "", "E"),
    ("parse", "\"\\u12\"", "  ", "E"),
    ("parse", "\"\\u12g4\"", "", "E"),
    ("parse", "\"\\u12g4\"", "  ", "E"),
    ("parse", "\"\\\"", "", "E"),
    ("parse", "\"\\\"", "  ", "E"),
    ("parse", "[1]x", "", "E"),
    ("parse", "[1]x", "  ", "E"),
    ("parse", "[1] 2", "", "E"),
    ("parse", "[1] 2", "  ", "E"),
    ("parse", "\u{feff}[1]", "", "E"),
    ("parse", "\u{feff}[1]", "  ", "E"),
    ("parse", "\u{a0}[1]", "", "E"),
    ("parse", "\u{a0}[1]", "  ", "E"),
    ("parse", "[1,2,3", "", "E"),
    ("parse", "[1,2,3", "  ", "E"),
    ("parse", "[\"a\u{2028}b\"]", "", "[\"a\u{2028}b\"]"),
    ("parse", "[\"a\u{2028}b\"]", "  ", "[\n  \"a\u{2028}b\"\n]"),
    ("parse", "\"\\u0000\"", "", "\"\\u0000\""),
    ("parse", "\"\\u0000\"", "  ", "\"\\u0000\""),
    ("parse", "\"\u{7f}\"", "", "\"\u{7f}\""),
    ("parse", "\"\u{7f}\"", "  ", "\"\u{7f}\""),
    ("parse", "{\"a\":[1,{\"b\":[]}],\"c\":{}}", "\t", "{\n\t\"a\": [\n\t\t1,\n\t\t{\n\t\t\t\"b\": []\n\t\t}\n\t],\n\t\"c\": {}\n}"),
    ("parse", "[[1,[2,[3]]]]", "abcdefghij", "[\nabcdefghij[\nabcdefghijabcdefghij1,\nabcdefghijabcdefghij[\nabcdefghijabcdefghijabcdefghij2,\nabcdefghijabcdefghijabcdefghij[\nabcdefghijabcdefghijabcdefghijabcdefghij3\nabcdefghijabcdefghijabcdefghij]\nabcdefghijabcdefghij]\nabcdefghij]\n]"),
    ("quote", "", "", "\"\""),
    ("quote", "a", "", "\"a\""),
    ("quote", "\"", "", "\"\\\"\""),
    ("quote", "\\", "", "\"\\\\\""),
    ("quote", "\n\r\t\u{8}\u{c}", "", "\"\\n\\r\\t\\b\\f\""),
    ("quote", "\u{1}\u{1f}", "", "\"\\u0001\\u001f\""),
    ("quote", "\u{2028}\u{2029}", "", "\"\u{2028}\u{2029}\""),
    ("quote", "é中", "", "\"é中\""),
    ("quote", "/", "", "\"/\""),
    ("parse", "{\"x\":1,\"4294967295\":2,\"1\":3}", "", "{\"1\":3,\"x\":1,\"4294967295\":2}"),
    ("parse", "{\"b\":1,\"4294967296\":2,\"4294967294\":3,\"007\":4,\"7\":5}", "", "{\"7\":5,\"4294967294\":3,\"b\":1,\"4294967296\":2,\"007\":4}"),
    ("parse", "{\"-0\":1,\"0\":2,\"00\":3,\"1e1\":4,\"10\":5}", "", "{\"0\":2,\"10\":5,\"-0\":1,\"00\":3,\"1e1\":4}"),
];

/// The same, for the texts that hold a lone surrogate, which a Rust string cannot: everything is in units.
const UNIT_CASES: &[(&str, &str, &str, &str)] = &[
    ("parse", "34,92,117,48,48,52,49,92,117,100,56,51,100,92,117,100,101,48,48,34", "", "34,65,55357,56832,34"),
    ("parse", "34,92,117,48,48,52,49,92,117,100,56,51,100,92,117,100,101,48,48,34", "32,32", "34,65,55357,56832,34"),
    ("quote", "55296", "", "34,92,117,100,56,48,48,34"),
    ("quote", "56320", "", "34,92,117,100,99,48,48,34"),
    ("quote", "55357,56832", "", "34,55357,56832,34"),
    ("quote", "55357", "", "34,92,117,100,56,51,100,34"),
    ("quote", "56832,55357", "", "34,92,117,100,101,48,48,92,117,100,56,51,100,34"),
];

fn units(s: &str) -> String {
    csv_of(&s.encode_utf16().collect::<Vec<u16>>())
}

/// The cases above, and the bounds of nesting.
pub fn all_pass() -> bool {
    let mut ok = true;
    for (op, a, b, want) in CASES {
        let got = answer(op, &units(a), &units(b));
        if got != units(want) && !(*want == "E" && got == "E") {
            eprintln!("json {} {:?} gap {:?}: wanted {:?}, got {:?}", op, a, b, want, got);
            ok = false;
        }
    }
    for (op, a, b, want) in UNIT_CASES {
        let got = answer(op, a, b);
        if got != *want {
            eprintln!("json {} {} gap {}: wanted {:?}, got {:?}", op, a, b, want, got);
            ok = false;
        }
    }
    // Nesting: a text of 1,000,000 arrays is read and dropped without a crash; one past the bound is refused.
    let deep = 1_000_000usize;
    let mut text: Vec<u16> = vec![0x5B; deep];
    text.extend(std::iter::repeat(0x5D).take(deep));
    match parse(&text) {
        Ok(v) => {
            let n = stringify(&v, &[]).len();
            if n != 2 * deep {
                eprintln!("json: a text of {} nested arrays came back with {} units", deep, n);
                ok = false;
            }
        }
        Err(_) => {
            eprintln!("json: a text of {} nested arrays was refused", deep);
            ok = false;
        }
    }
    let too_deep: Vec<u16> = vec![0x5B; MAX_DEPTH + 1];
    if parse(&too_deep) != Err(JsonError::TooDeep) {
        eprintln!("json: a text nested past MAX_DEPTH was not refused as too deep");
        ok = false;
    }
    let mut objects: Vec<u16> = Vec::new();
    for _ in 0..MAX_DEPTH + 1 {
        objects.extend("{\"a\":".encode_utf16());
    }
    if parse(&objects) != Err(JsonError::TooDeep) {
        eprintln!("json: objects nested past MAX_DEPTH were not refused as too deep");
        ok = false;
    }
    ok
}
