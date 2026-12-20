// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT
//
// The oracle for tools/compare_json.py and the cases of src/json/check.rs: one line in, one answer out.
// Line: op TAB a TAB b. a is the units of a string as numbers separated by commas; for `parse`, b is the gap, in the same
// form. The answer is the units of the resulting string in the same form, or E when the text is not JSON.
const readline = require('readline');
const rl = readline.createInterface({ input: process.stdin, crlfDelay: Infinity });
function units(csv) { return csv === '' ? '' : String.fromCharCode(...csv.split(',').map(Number)); }
function csv(s) { const out = new Array(s.length); for (let i = 0; i < s.length; i++) out[i] = s.charCodeAt(i); return out.join(','); }
function run(op, a, b) {
  switch (op) {
    case 'parse': return csv(JSON.stringify(JSON.parse(units(a)), null, units(b)));
    case 'quote': return csv(JSON.stringify(units(a)));
  }
  throw new Error('op ' + op);
}
rl.on('line', (line) => {
  const [op, a = '', b = ''] = line.split('\t');
  let out;
  try { out = run(op, a, b); } catch (e) { out = 'E'; }
  process.stdout.write(out + '\n');
});
