// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT
//
// The oracle for tools/compare_bigint.py and the cases of src/bigint/check.rs: one line in, one answer out.
// Line: op TAB a TAB b. Answers: a decimal string, E (an error that the operation throws), S (a SyntaxError).
const readline = require('readline');
const rl = readline.createInterface({ input: process.stdin });
const buf = new DataView(new ArrayBuffer(8));
function numFromHex(h) { buf.setBigUint64(0, BigInt('0x' + h)); return buf.getFloat64(0); }
function hexOfNum(x) { buf.setFloat64(0, x); return buf.getBigUint64(0).toString(16).padStart(16, '0'); }
function units(csv) { return csv === '' ? '' : String.fromCharCode(...csv.split(',').map(Number)); }
function run(op, a, b) {
  switch (op) {
    case 'add': return String(BigInt(a) + BigInt(b));
    case 'sub': return String(BigInt(a) - BigInt(b));
    case 'mul': return String(BigInt(a) * BigInt(b));
    case 'div': return String(BigInt(a) / BigInt(b));
    case 'rem': return String(BigInt(a) % BigInt(b));
    case 'pow': return String(BigInt(a) ** BigInt(b));
    case 'shl': return String(BigInt(a) << BigInt(b));
    case 'shr': return String(BigInt(a) >> BigInt(b));
    case 'and': return String(BigInt(a) & BigInt(b));
    case 'or': return String(BigInt(a) | BigInt(b));
    case 'xor': return String(BigInt(a) ^ BigInt(b));
    case 'not': return String(~BigInt(a));
    case 'neg': return String(-BigInt(a));
    case 'cmp': { const x = BigInt(a), y = BigInt(b); return x < y ? '-1' : x > y ? '1' : '0'; }
    case 'cmpnum': { const x = BigInt(a), y = numFromHex(b); if (y !== y) return 'U'; return x < y ? '-1' : x > y ? '1' : '0'; }
    case 'tonum': return hexOfNum(Number(BigInt(a)));
    case 'fromnum': return String(BigInt(numFromHex(a)));
    case 'tostr': return BigInt(a).toString(Number(b));
    case 'parse': { try { return String(BigInt(units(a))); } catch (e) { if (e instanceof SyntaxError) return 'S'; throw e; } }
    case 'asint': return String(BigInt.asIntN(Number(b), BigInt(a)));
    case 'asuint': return String(BigInt.asUintN(Number(b), BigInt(a)));
  }
  throw new Error('op ' + op);
}
rl.on('line', (line) => {
  const [op, a = '', b = ''] = line.split('\t');
  let out;
  try { out = run(op, a, b); } catch (e) { out = 'E'; }
  process.stdout.write(out + '\n');
});
