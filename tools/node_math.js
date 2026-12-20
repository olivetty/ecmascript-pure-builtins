// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT
//
// The oracle for tools/compare_math.py and the cases of src/math/check.rs: one line in, one answer out.
// Line: op TAB a TAB b. a (and b) are floats as 16 hexadecimal digits of their bits; for max, min and hypot, a is a list
// of them separated by commas. The answer is the 16 digits of the float (NaN is always 7ff8000000000000).
const readline = require('readline');
const rl = readline.createInterface({ input: process.stdin });
const buf = new DataView(new ArrayBuffer(8));
function numFromHex(h) { buf.setBigUint64(0, BigInt('0x' + h)); return buf.getFloat64(0); }
function hexOfNum(x) { if (x !== x) return '7ff8000000000000'; buf.setFloat64(0, x); return buf.getBigUint64(0).toString(16).padStart(16, '0'); }
const one = ['abs', 'acos', 'acosh', 'asin', 'asinh', 'atan', 'atanh', 'cbrt', 'ceil', 'clz32', 'cos', 'cosh', 'exp', 'expm1', 'f16round', 'floor', 'fround', 'log', 'log1p', 'log10', 'log2', 'round', 'sign', 'sin', 'sinh', 'sqrt', 'tan', 'tanh', 'trunc'];
const two = ['atan2', 'imul', 'pow'];
const many = ['max', 'min', 'hypot'];
function run(op, a, b) {
  if (one.includes(op)) return hexOfNum(Math[op](numFromHex(a)));
  if (two.includes(op)) return hexOfNum(Math[op](numFromHex(a), numFromHex(b)));
  if (many.includes(op)) return hexOfNum(Math[op](...(a === '' ? [] : a.split(',').map(numFromHex))));
  throw new Error('op ' + op);
}
rl.on('line', (line) => {
  const [op, a = '', b = ''] = line.split('\t');
  let out;
  try { out = run(op, a, b); } catch (e) { out = 'E'; }
  process.stdout.write(out + '\n');
});
