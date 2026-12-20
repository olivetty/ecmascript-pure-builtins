// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT
//
// The oracle for tools/compare_number.py and the cases of src/number/check.rs: one line in, one answer out.
// Line: op TAB a TAB b. a is a float as 16 hexadecimal digits of its bits, or the units of a string as numbers separated
// by commas. The answer is a string, the 16 digits of a float (NaN is always 7ff8000000000000), or E for an error.
const readline = require('readline');
const rl = readline.createInterface({ input: process.stdin });
const buf = new DataView(new ArrayBuffer(8));
function numFromHex(h) { buf.setBigUint64(0, BigInt('0x' + h)); return buf.getFloat64(0); }
function hexOfNum(x) { if (x !== x) return '7ff8000000000000'; buf.setFloat64(0, x); return buf.getBigUint64(0).toString(16).padStart(16, '0'); }
function units(csv) { return csv === '' ? '' : String.fromCharCode(...csv.split(',').map(Number)); }
function run(op, a, b) {
  switch (op) {
    case 'tostr': return String(numFromHex(a));
    case 'radix': return numFromHex(a).toString(Number(b));
    case 'fixed': return numFromHex(a).toFixed(Number(b));
    case 'exp': return b === '-' ? numFromHex(a).toExponential() : numFromHex(a).toExponential(Number(b));
    case 'prec': return numFromHex(a).toPrecision(Number(b));
    case 'num': return hexOfNum(Number(units(a)));
    case 'pfloat': return hexOfNum(parseFloat(units(a)));
    case 'pint': return hexOfNum(parseInt(units(a), Number(b)));
    case 'int32': return String(numFromHex(a) | 0);
    case 'uint32': return String(numFromHex(a) >>> 0);
    case 'int16': return String(new Int16Array([numFromHex(a)])[0]);
    case 'uint16': return String(new Uint16Array([numFromHex(a)])[0]);
    case 'int8': return String(new Int8Array([numFromHex(a)])[0]);
    case 'uint8': return String(new Uint8Array([numFromHex(a)])[0]);
  }
  throw new Error('op ' + op);
}
rl.on('line', (line) => {
  const [op, a = '', b = ''] = line.split('\t');
  let out;
  try { out = run(op, a, b); } catch (e) { out = 'E'; }
  process.stdout.write(out + '\n');
});
