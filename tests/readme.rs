//! The example at the top of README.md, as it is written there.

use ecmascript_pure_builtins::{bigint::BigInt, date, json, number};

#[test]
fn readme_example() {
    let units = |s: &str| s.encode_utf16().collect::<Vec<u16>>();

    let p = BigInt::from_u64(2).pow(&BigInt::from_u64(100)).unwrap();
    assert_eq!(p.to_string_radix(36), "3ewfdnca0n6ld1ggvfgg");

    assert_eq!(number::to_string(0.1 + 0.2), "0.30000000000000004");
    assert_eq!(number::to_fixed(1.005, 2), "1.00");
    assert_eq!(number::string_to_number(&units("  0x1F  ")), 31.0);

    let t = date::parse(&units("Tue, 01 Mar 2022 10:00:00 GMT"));
    assert_eq!(date::to_iso_string(t).unwrap(), "2022-03-01T10:00:00.000Z");
    assert_eq!(date::parse(&units("Mar 1, 2022 10:00 AM")), t);

    let v = json::parse(&units(r#"{"a":[1,2]}"#)).unwrap();
    assert_eq!(String::from_utf16_lossy(&json::stringify(&v, &[])), r#"{"a":[1,2]}"#);
}
