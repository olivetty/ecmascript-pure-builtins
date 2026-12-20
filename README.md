# ecmascript-pure-builtins: BigInt, Number, Math, JSON and Date of JavaScript, built with Rattle

The parts of JavaScript's standard library that need no interpreter, as pure Rust functions on UTF-16 code units and
`f64`: **BigInt**, the conversions between a **Number** and its text, **Math**, **JSON** (`parse` and `stringify`) and
**Date** (the time arithmetic, the text of a date, and `Date.parse` with the legacy formats that pages rely on). No
dependencies, no `unsafe`, and Rattle's compiler proves it memory-safe for any input (see "Built with Rattle").

Each module was held against Node 26.7.0 (V8) on random cases: **BigInt, Number and Date on 900,000 cases each, JSON on
300,000, with no difference**; the `Math` functions that the language fixes to the bit on 338,247 cases, with no
difference. `Date.parse` is a port of V8's `DateParser`: of the 423,587 strings that were given to it, about 43% were dates (ISO and
the legacy formats that real pages write) and most of the others were one or two edits from one, and it answered as V8
does on every one. The comparison also found a bug in Node itself (26.7.0's `JSON.parse` is not deterministic: see
"Measured") and a loss of precision in Rust's `f64::atanh` (10^14 units in the last place away from V8 near -1; here it is
fdlibm's algorithm).

Adapted from [Lumen](https://github.com/lucid-softworks/lumen) (BigInt, the logic of `parseFloat` and `parseInt`), V8
(`Date.parse`, `hypot`, the printer of a number in a radix) and fdlibm (`atanh`); the rest is written from ECMA-262.
It builds with cargo and with [Rattle](https://github.com/anthropics/rattle).

```rust
use ecmascript_pure_builtins::{bigint::BigInt, date, json, number};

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
```

`cargo run --release --example tour` runs a longer version; the values in it are those that Node 26.7.0 prints.

## What is in it

| Module | What | Notes |
|---|---|---|
| `bigint` | sign and magnitude in `u64` limbs; `+ - * / % **`, shifts, `& \| ^ ~`, `asIntN`, `asUintN`, `Number(bigint)` (half to even), the exact comparison with a float, text in any radix, the `StringToBigInt` grammar | at most 2^20 bits; V8's bound is about 2^30 and its multiplication is faster than the schoolbook one used here (the product of two numbers of 2^19 bits took 64 ms and the division of that product by one of them 44 ms, in one run of a release build) |
| `number` | `Number::toString` (shortest digits) and in any radix (V8's algorithm, which the language leaves to the engine), `toFixed`, `toExponential`, `toPrecision` (exact, with big integers, a tie rounded up), `Number("...")`, `parseFloat`, `parseInt`, `ToInt32` and the other integer conversions | |
| `math` | every function of `Math` that is a function of its arguments, `f16round` included | no `random` and no `sumPrecise`; see below for how far `sin` and its kind agree with V8 |
| `json` | an iterative parser (no recursion, so a million `[` is an error and not a stack overflow), a `stringify` with a gap, `QuoteJSONString` with lone surrogates as `\udXXX`, object keys in the order a JavaScript object keeps them | no `reviver`, `replacer` or `toJSON`: they need an interpreter. Depth at most 2^20 |
| `date` | `MakeTime`, `MakeDay`, `MakeDate`, `TimeClip`, `Date.UTC`, the fields of a time value, `toISOString`, `toString`, `toDateString`, `toTimeString`, `toUTCString`, and `Date.parse` as a port of V8's `DateParser` | **local time is UTC**, like Node under `TZ=UTC`; no zones with rules, no `toLocale*String`, no `Intl` |

## Build and test

```bash
cargo +nightly-2026-08-15 test --release
cargo +nightly-2026-08-15 test
cargo +nightly-2026-08-15 run --release --example tour
```

Only that nightly was tried. With Rattle: clone it, put `common --override_module=rattle=/path/to/rattle/rattle` in
`user.bazelrc` (not in git), and run `bazel build //:ecmascript_pure_builtins`. The comparisons with Node need `node`
and `python3`.

## Measured

`cargo test` (in both the debug and the release profile, so with overflow checks) runs the table of cases of each module:
answers that Node gave when the cases were written.

Against Node 26.7.0 on Linux x86-64, with a Rust nightly (`nightly-2026-08-15`), seeds 31, 32 and 33
(`tools/compare_*.py`, 300,000 cases for each seed, 100,000 for `json`; the logs are not in the repository):

| Module | Cases | Differences |
|---|---|---|
| bigint | 900,000 (add, sub, mul, div, rem, pow, shifts, bit operations, `asIntN`, `asUintN`, conversions, comparisons, text in any radix, parsing), with numbers up to some thousands of bits and the edges around powers of two | **0** |
| number | 900,000 (from random bit patterns, short decimals where `toFixed` has ties, powers of two and ten and their neighbours, and strings written in many ways) | **0** |
| date | 900,000, of which 423,587 are strings given to `Date.parse` (about 43% of them are dates, and most of the others are one or two edits from one), run with `TZ=UTC` | **0** |
| json | 300,000 texts (random trees with random white space, every kind of escape, lone surrogates, and each text again with one or two edits) | **0** |
| math, exact | 338,247 cases of the functions that the language fixes to the bit | **0** |
| math, elementary | 561,753 cases of `sin`, `exp` and the others that the language calls "implementation-approximated" | 96.97% bit for bit; 3.02% (16,988) one unit in the last place away; 14 two away; 1 three away |

**A bug of Node's.** Node 26.7.0 is not deterministic on `JSON.parse`: in rare runs a key written with an escape
(`"\u0063"`, `"\n"`) is read as a single backslash. `tools/compare_json.py` runs Node twice and asks Python's `json`
module to settle the cases where they differ. In these 300,000 texts that happened in 3 cases (2 where Node's answer was
wrong by Python's parser, 1 where Node's two runs differ), and the crate agreed with the right answer each time. It was
reproduced by an independent run of the same cases; it has not been reported to the Node project.

**Math, the elementary functions.** They call Rust's `f64` methods, which call the platform's C library; V8 has its own
port of fdlibm. NaN, the infinities and the signed zeros agreed on every case. The result depends on the C library, and
only glibc was tried. The case that is three away is `tanh(0.5157665673570757)`, which the tool counts as a failure since it
allows two. `atanh` is computed as fdlibm does, because Rust's `f64::atanh` computes `0.5 * ((2x) / (1 - x)).ln_1p()` on the
signed value and was up to 97,551,793,252,584 units in the last place away from V8's answer (17 cases of 100,000, found by this
comparison); on 28,135 `atanh` cases of three seeds, 28,134 answers are the same bit for bit and 1 is one unit away.

Reproduce:

```bash
cargo build --release --example lines
python3 -I tools/compare_bigint.py target/release/examples/lines /path/to/node --seed 31 --count 300000
```
(the same for `number`, `math`, `json` and `date`).

Measured earlier, in the project this code was taken from, and not run again here (it was built there with another
compiler, and the numbers are in the notes of that project, not in this repository): 4 x 250,000 BigInt cases and
division on every combination of edge limbs (19,393,472 divisions, none wrong); 8 to 10 million number cases; 1,200,000
`Date` cases; 14 of 15 deliberately planted bugs in `Date` refused by the tables or the comparison (the 15th changes
nothing observable); and cargo-fuzz runs on all five modules (between 774,891 and 40,674,636 runs each) with no crash.
The fuzz targets are not in this repository.

## Limits

- This is no engine: nothing here runs JavaScript. A caller that has an interpreter calls these functions for the
  built-ins. `json` has no `reviver`, `replacer` or `toJSON`, which need one; `math` has no `random` and no `sumPrecise`.
- `date`: the local zone is UTC, like Node under `TZ=UTC`; there are no zones with rules, no `toLocale*String` and no
  `Intl`. The legacy `Date.parse` formats are V8's, quirks included (a date of two parts gets the year 2001; a NUL ends
  the text), because pages written against V8 read them so.
- `bigint` stops at 2^20 bits, where V8's bound is about 2^30; its multiplication is the schoolbook one (the product of
  two numbers of 2^19 bits took 64 ms and the division of that product by one of them 44 ms, in one run of a release
  build). No other timing is given.
- `json`: the depth is at most 2^20. `json::stringify` with a gap on a very deep tree writes an output whose size grows
  with the square of the depth, with no bound on it (V8 throws at its maximum string length): a tree 2^20 levels deep did
  not finish in 5 s.
- The functions that take a radix or a precision (`to_string_radix`, `to_precision`, `BigInt::parse_digits`) panic when it
  is out of the language's range; the caller makes the `RangeError` first.
- The elementary `Math` functions depend on the platform's C library (above).
- Only `nightly-2026-08-15` was tried. The code uses no `#![feature]`.

## Built with Rattle

[Rattle](https://github.com/anthropics/rattle) is a Rust dialect whose compiler proves memory safety. This code was
adapted and used as a test of it. It is plain `.rs`, so what Rattle proves is memory safety, and every `+`, index and
cast is a run-time check; no contracts are written for it, so nothing beyond memory safety is proved.
`MODULE.bazel` and `BUILD.bazel` build it with Rattle (see "Build and test").

Measured for this repository on 2026-12-20, with Rattle at commit `3237c1496` and its compiler whose SHA-256 is
`f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0`: `bazel build //:ecmascript_pure_builtins` finished without error in 93 s on one
machine (that includes proving Rattle's own standard library, which is built first), and wrote the crate's `.theorem`, not
an `.unproved` file. That is a build of a library: **no program built by Rattle from this code was run here**, so the
comparisons with Node in this repository are those of the cargo build.

In the project this code was taken from, the elementary functions of `Math` were Rattle's own and the shortest digits of
a number came from Rattle's `{:e}`; here they are those of Rust's standard library and the platform's C library, which is
why the results of `Math` were measured again for this repository. What a program built by Rattle from *this* code gives
for `Math.sin` was not measured: the `Math` comparison above says nothing about it.

## Sources

Read, and what each decided (ECMA-262 is the text of the language, V8 and Node the yardstick):
V8's [`conversions.cc`](https://github.com/v8/v8/blob/main/src/numbers/conversions.cc) (the printers and `parseInt`),
[`bigint.h`](https://github.com/v8/v8/blob/main/src/objects/bigint.h) (`kMaxLengthBits`),
[`math.tq`](https://github.com/v8/v8/blob/main/src/builtins/math.tq) (`MathHypot`),
[`ieee754.cc`](https://github.com/v8/v8/blob/main/src/base/ieee754.cc) (what V8's elementary functions are),
[`dateparser.h`](https://github.com/v8/v8/blob/main/src/date/dateparser.h),
[`dateparser-inl.h`](https://github.com/v8/v8/blob/main/src/date/dateparser-inl.h),
[`dateparser.cc`](https://github.com/v8/v8/blob/main/src/date/dateparser.cc) and
[`builtins-date.cc`](https://github.com/v8/v8/blob/main/src/builtins/builtins-date.cc) (`MakeDay`); Knuth, *TAOCP* vol. 2,
4.3.1, Algorithm D, and Hacker's Delight's [`divmnu64.c`](https://www.hackersdelight.org/hdcodetxt/divmnu64.c.txt);
Howard Hinnant's [date algorithms](https://howardhinnant.github.io/date_algorithms.html); Lumen's `bigint.rs` and
`builtins/globals.rs`.

## Origin and licences

- `bigint` is adapted from the BigInt of [Lumen](https://github.com/lucid-softworks/lumen) (commit `8d5c43b5353e`),
  Copyright (c) 2026 Lucid Softworks limited, MIT: [LICENSE-LUMEN](LICENSE-LUMEN). So is the logic of `parseFloat` and
  `parseInt` in `number/parse.rs`.
- `Date.parse` is a port of V8's `DateParser` (`src/date/dateparser*.h`, `.cc`), `make_day` follows V8's `MakeDay`
  (`builtins-date.cc`), `hypot` follows V8's `MathHypot` (`math.tq`) and the printer of a number in a radix other than
  10 follows V8's `DoubleToRadixStringView` (`conversions.cc`). V8 is BSD-3-Clause, Copyright the V8 project authors:
  [LICENSE-V8](LICENSE-V8). The structure and the quirks are kept on purpose; the code is Rust and was written, not
  translated by a tool.
- `atanh` follows fdlibm: [LICENSE-FDLIBM](LICENSE-FDLIBM).
- The rest is written for this repository, from the text of ECMA-262, and is MIT: [LICENSE](LICENSE).
