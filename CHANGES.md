# Where each part comes from, and what was changed

Lumen is [lucid-softworks/lumen](https://github.com/lucid-softworks/lumen) at commit `8d5c43b5353e` (MIT). The sources
that were read are listed in README.md. Where Lumen and V8 differed, the code here follows V8, because Node is the
yardstick.

## bigint

Adapted from `crates/lumen/src/bigint.rs`, and cut into `mag.rs` (the magnitudes), `ops.rs` (the signed operations),
`float.rs` (floats) and `text.rs` (text).

- The representation (a sign and a magnitude of `u64` limbs, least significant first) and the schoolbook sum,
  difference and product are Lumen's.
- **Division** is Knuth's Algorithm D (TAOCP vol. 2, 4.3.1; the add-back step was checked against Hacker's Delight's
  `divmnu64.c`). Lumen's went bit by bit. The shifts and the operations by one limb are new.
- **Text**: Lumen divided the whole number once for each digit to write it, and multiplied it once for each digit to
  read it; here a limb takes a chunk of digits at a time.
- **A bound**: 2^20 bits, `BigError::TooBig` past it.
- `Number(bigint)` rounds half to even; the comparison with a float is exact (a float that is not an integer is
  between two BigInts). The comparison of a float zero with a nonzero BigInt gave "equal" in the first version of
  this code, and was found by the comparison with Node (64 cases of 100,000).

## number

Written for this repository from ECMA-262 and V8's `conversions.cc`, with these exceptions: the logic of `parseFloat`
and `parseInt` in `parse.rs` follows Lumen's (`builtins/globals.rs`), with the digits made exact by `BigInt`.

- The shortest digits come from Rust's `{:e}`. Rust rounds an exact tie to the larger digit and the language wants the
  even one (`2.98023223876953125e-8` and `21352201175232.8125` were wrong); `shortest.rs` corrects that case.
- `toFixed`, `toExponential` and `toPrecision` are exact, on big integers, a tie rounded up; the exponent of
  `toPrecision` is made exact against the powers of ten (`9.9999999999999995e-7` was wrong).
- The radix printer follows V8's `DoubleToRadixStringView`, whose integer loop tests `integer / radix >= 2^53` with a
  float remainder. `parseInt` in a radix that is not a power of two approximates in 32-bit parts, as V8 does.

## math

Written from the specification. `hypot` follows V8's `MathHypot` (the scaling by the largest value and Kahan's compensated
sum). `round`, `f16round` and the others of exact result are exact on the bits of the float.

- The elementary functions call Rust's `f64` methods.
- **`atanh` is not Rust's.** `f64::atanh` computes `0.5 * ((2x) / (1 - x)).ln_1p()` on the signed value; for `x` near
  -1 that cancels catastrophically (`Math.atanh(-0.9999999999999999)` was 97,551,793,252,584 units in the last place
  away from V8's answer, found by the comparison with Node, 17 cases of 100,000). It is now computed as fdlibm does, on
  the absolute value with the sign put back, and then gave, on 28,135 `atanh` cases of three seeds, 28,134 answers the same bit for bit and 1 one unit in the last place away.

## json

Written from the specification. The parser is a loop with an explicit stack and the tree has an `impl Drop` that also
loops (a tree a million levels deep dropped by nested calls overflowed the stack, found by the comparison). A comma
after the last array element was accepted in the first version (found by the comparison).

## date

Written from the specification and from V8: `Date.parse` is a port of V8's `DateParser` (the scanner, the keyword table,
the three composers, the ES5 parser and the legacy loop, in `scan.rs`, `compose.rs` and `parse.rs`); `make_day` has
V8's bounds and its 32-bit integer arithmetic (found by the comparison: a month of -7,000,000 was a day off, because V8's
divisions round toward zero below the year -399,999). The fields of a time value use Howard Hinnant's `civil_from_days`.
Local time is UTC.

## Files kept small

One concern in a file, and no file over 600 lines (the largest is 386).
