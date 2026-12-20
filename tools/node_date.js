// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT
//
// The oracle for tools/compare_date.py and the cases of src/date/check.rs: one line in, one answer out. Run it with TZ=UTC:
// the local time of this crate is UTC.
// Line: op TAB a TAB b. For `parse`, a is the units of a string as numbers separated by commas. For the others a is a time
// value as the 16 hexadecimal digits of the float's bits; for `utc`, a is a list of such floats separated by commas.
// The answer is a string, or E when the language throws.
process.env.TZ = 'UTC';
const readline = require('readline');
const rl = readline.createInterface({ input: process.stdin });
const buf = new DataView(new ArrayBuffer(8));
function numFromHex(h) { buf.setBigUint64(0, BigInt('0x' + h)); return buf.getFloat64(0); }
function units(csv) { return csv === '' ? '' : String.fromCharCode(...csv.split(',').map(Number)); }
function run(op, a, b) {
  switch (op) {
    case 'parse': return String(Date.parse(units(a)));
    case 'iso': return new Date(numFromHex(a)).toISOString();
    case 'str': return new Date(numFromHex(a)).toString();
    case 'date': return new Date(numFromHex(a)).toDateString();
    case 'time': return new Date(numFromHex(a)).toTimeString();
    case 'utcs': return new Date(numFromHex(a)).toUTCString();
    case 'fields': {
      const d = new Date(numFromHex(a));
      if (isNaN(d)) return 'NaN';
      return [d.getUTCFullYear(), d.getUTCMonth(), d.getUTCDate(), d.getUTCHours(), d.getUTCMinutes(), d.getUTCSeconds(), d.getUTCMilliseconds(), d.getUTCDay()].join(',');
    }
    case 'utc': return String(Date.UTC(...(a === '' ? [] : a.split(',').map(numFromHex))));
    case 'local': return String(new Date(...(a === '' ? [] : a.split(',').map(numFromHex))).getTime());
  }
  throw new Error('op ' + op);
}
rl.on('line', (line) => {
  const [op, a = '', b = ''] = line.split('\t');
  let out;
  try { out = run(op, a, b); } catch (e) { out = 'E'; }
  process.stdout.write(out + '\n');
});
