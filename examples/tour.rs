//! A short tour: each module called once, with what Node prints for the same line in a comment.

use ecmascript_pure_builtins::{bigint::BigInt, date, json, math, number};

fn units(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

fn main() {
    // BigInt: 2n ** 100n, in decimal and in base 36.
    let two = BigInt::from_u64(2);
    let p = two.pow(&BigInt::from_u64(100)).unwrap();
    println!("{}", p.to_string_radix(10)); // 1267650600228229401496703205376
    println!("{}", p.to_string_radix(36)); // 3ewfdnca0n6ld1ggvfgg
    println!("{:?}", BigInt::from_u64(1).div(&BigInt::zero()).map_err(|e| e.message())); // RangeError: Division by zero

    // Numbers and text.
    println!("{}", number::to_string(0.1 + 0.2)); // 0.30000000000000004
    println!("{}", number::to_string_radix(255.5, 16)); // ff.8
    println!("{}", number::to_fixed(1.005, 2)); // 1.00
    println!("{}", number::to_precision(123456.0, 2)); // 1.2e+5
    println!("{}", number::string_to_number(&units("  0x1F  "))); // 31
    println!("{}", number::parse_float(&units("3.14abc"))); // 3.14
    println!("{}", number::to_int32(4294967297.0)); // 1

    // Math: the exact ones are bit for bit what V8 gives.
    println!("{}", math::round(-2.5)); // -2
    println!("{}", math::hypot(&[3.0, 4.0])); // 5
    println!("{}", math::f16round(1.337)); // 1.3369140625

    // JSON.
    let v = json::parse(&units(r#"{"a":[1,2,{"b":null}],"a":"again"}"#)).unwrap();
    let text = json::stringify(&v, &units("  "));
    println!("{}", String::from_utf16_lossy(&text));
    println!("{}", json::parse(&units("[1,")).unwrap_err().message(&units("[1,"))); // Unexpected end of JSON input

    // Date: the time value is milliseconds since 1970 (as a float), and local time is UTC.
    let t = date::parse(&units("Tue, 01 Mar 2022 10:00:00 GMT"));
    println!("{}", t); // 1646128800000
    println!("{}", date::to_iso_string(t).unwrap()); // 2022-03-01T10:00:00.000Z
    println!("{}", date::parse(&units("Mar 1, 2022 10:00 AM"))); // 1646128800000
    println!("{}", date::to_string(t)); // Tue Mar 01 2022 10:00:00 GMT+0000 (Coordinated Universal Time)
}
