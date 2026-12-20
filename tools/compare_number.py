#!/usr/bin/env python3
# Copyright 2026 olivetty (https://github.com/olivetty)
# SPDX-License-Identifier: MIT
"""Compares this crate's number conversions with Node's, on random cases.

    python3 -I tools/compare_number.py ENGINE NODE [--seed N] [--count N] [--args ARGS] [--work DIR]

Each case is a line `op TAB a TAB b` (the operations of tools/node_number.js: `tostr`, `radix`, `fixed`, `exp`,
`prec`, `num`, `pfloat`, `pint` and the integer conversions); Node and `ENGINE number` each answer every line, and
a case is a difference when the answers are not the same text. Floats are written as the 16 digits of their bits, so
that NaN, -0 and the last bit are exact. The floats are random bit patterns, decimals with few digits (the ties of
toFixed are there: 0.5, 2.5, 1.005), integers, powers of two and ten and their neighbours by one bit, and the limits
of the format; the strings are numbers written in many ways with spaces, signs, prefixes and garbage.
"""
import os
import random
import struct
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
NODE_SCRIPT = os.path.join(HERE, "node_number.js")


def bits_of(x):
    return struct.unpack(">Q", struct.pack(">d", x))[0]


def float_of(bits):
    return struct.unpack(">d", struct.pack(">Q", bits))[0]


def hexf(x):
    return "%016x" % bits_of(x)


def random_float(rng):
    kind = rng.choice(["bits", "bits", "dec", "dec", "int", "half", "pow2", "pow10", "near", "limit", "small", "special"])
    if kind == "bits":
        return float_of(rng.getrandbits(64))
    if kind == "dec":
        digits = rng.randint(1, 17)
        v = float("%de%d" % (rng.getrandbits(digits * 3) % (10 ** digits), rng.randint(-30, 30)))
        return -v if rng.random() < 0.4 else v
    if kind == "int":
        v = float(rng.choice([rng.randint(0, 1000), rng.getrandbits(rng.randint(1, 80)), 2 ** 53, 2 ** 53 + 2, 10 ** 21, 10 ** 21 - 1]))
        return -v if rng.random() < 0.4 else v
    if kind == "half":
        v = rng.randint(0, 5000) / rng.choice([2, 4, 8, 16, 1000, 100, 10])
        return -v if rng.random() < 0.4 else v
    if kind == "pow2":
        return float(2) ** rng.randint(-1074, 1023) if rng.random() < 0.9 else 2.0 ** rng.randint(-60, 60)
    if kind == "pow10":
        try:
            return float("1e%d" % rng.randint(-324, 308))
        except OverflowError:
            return 1e308
    if kind == "near":
        base = random_float(rng)
        b = bits_of(base) + rng.choice([-2, -1, 1, 2])
        return float_of(b & 0xFFFFFFFFFFFFFFFF)
    if kind == "limit":
        return rng.choice([1.7976931348623157e308, 2.2250738585072014e-308, 5e-324, 2.225073858507201e-308, 9007199254740993.0, 0.1, 0.2, 0.3, 1e21, 1e-7, 1e-6, 123456789012345680000.0, 4.35, 1.005, 8.345, 0.000001, 1e23, 5e-7])
    if kind == "small":
        return rng.uniform(-10, 10) * 10 ** rng.randint(-8, 3)
    return rng.choice([float("inf"), float("-inf"), float("nan"), 0.0, -0.0])


def random_string(rng):
    ws = ["", "", "", " ", "\t", "\n", "\u00a0", "\u3000", "\ufeff", "\u2028", "\u200b", "\u180e"]
    sign = rng.choice(["", "", "", "+", "-"])
    kind = rng.choice(["dec", "dec", "float", "float", "prefix", "special", "garbage", "long", "mixed"])
    if kind == "dec":
        body = str(rng.getrandbits(rng.randint(1, 70)))
        if rng.random() < 0.5:
            body += "." + str(rng.getrandbits(rng.randint(1, 40)))
        if rng.random() < 0.3:
            body += rng.choice("eE") + rng.choice(["", "+", "-"]) + str(rng.randint(0, 400))
    elif kind == "float":
        x = random_float(rng)
        body = rng.choice([repr(abs(x)), "%.17g" % abs(x), "%e" % abs(x), "%.3f" % abs(x) if abs(x) < 1e15 else repr(abs(x))])
        if body in ("inf", "nan"):
            body = rng.choice(["Infinity", "NaN", "inf", "nan", "infinity", "Inf"])
    elif kind == "prefix":
        radix = rng.choice(["0x", "0X", "0o", "0O", "0b", "0B"])
        base = {"x": 16, "o": 8, "b": 2}[radix[1].lower()]
        digits = "".join(rng.choice("0123456789abcdefABCDEF"[: (base if base < 16 else 22)]) for _ in range(rng.randint(0, 30)))
        if rng.random() < 0.2:
            digits += rng.choice("g9zG_.")
        body = radix + digits
    elif kind == "special":
        body = rng.choice(["Infinity", "infinity", "INFINITY", "Infinityx", "NaN", "nan", "", ".", "e5", "1e", "1e+", ".e1", "1.", ".5", "-.5e-3", "+.5", "00012", "0.0000001", "1_000", "0x", "0b2", "1,5", "1 2", "١٢٣", "Infinit", "- 1"])
    elif kind == "garbage":
        body = "".join(rng.choice("0123456789+-.eExXoObB _abcINF\u00e9") for _ in range(rng.randint(0, 12)))
    elif kind == "long":
        body = "".join(rng.choice("0123456789") for _ in range(rng.randint(20, 420)))
        if rng.random() < 0.5:
            body = body[: rng.randint(1, len(body))] + "." + body[rng.randint(1, len(body)) :]
        if rng.random() < 0.4:
            body += "e" + rng.choice(["", "-", "+"]) + str(rng.randint(0, 700))
    else:
        body = str(rng.getrandbits(40)) + rng.choice(["px", "e3x", ".5.5", "abc", "n", " 7", "\u00e9"])
    s = rng.choice(ws) + sign + body + rng.choice(ws)
    return s


def units(s):
    b = s.encode("utf-16-le")
    return ",".join(str(int.from_bytes(b[i:i + 2], "little")) for i in range(0, len(b), 2))


def make_case(rng):
    op = rng.choice(["tostr", "tostr", "tostr", "radix", "radix", "fixed", "fixed", "exp", "exp", "prec", "prec", "num", "num", "pfloat", "pfloat", "pint", "pint", "int32", "uint32", "int16", "uint16", "int8", "uint8"])
    if op in ("num", "pfloat"):
        return "%s\t%s\t" % (op, units(random_string(rng)))
    if op == "pint":
        radix = rng.choice([0, 0, 10, 16, 2, 8, 36, rng.randint(2, 36), 1, 37, -5, rng.randint(-2 ** 31, 2 ** 31 - 1)])
        return "pint\t%s\t%d" % (units(random_string(rng)), radix)
    a = hexf(random_float(rng))
    if op == "radix":
        return "radix\t%s\t%d" % (a, rng.randint(2, 36))
    if op == "fixed":
        return "fixed\t%s\t%d" % (a, rng.choice([0, 1, 2, 3, rng.randint(0, 25), rng.randint(0, 100), 101, -1]))
    if op == "exp":
        return "exp\t%s\t%s" % (a, rng.choice(["-", "-", "0", "1", "2", rng.randint(0, 25), rng.randint(0, 100), "101"]))
    if op == "prec":
        return "prec\t%s\t%s" % (a, rng.choice([1, 2, 3, rng.randint(1, 25), rng.randint(1, 100), 0, 101]))
    return "%s\t%s\t" % (op, a)


def run(cmd, lines):
    p = subprocess.run(cmd, input="".join(l + "\n" for l in lines), capture_output=True, text=True, preexec_fn=lambda: __import__("resource").setrlimit(__import__("resource").RLIMIT_CORE, (0, 0)))
    out = p.stdout.split("\n")
    if out and out[-1] == "":
        out.pop()
    return out, p.returncode, p.stderr


def main():
    argv = sys.argv[1:]
    opts = {"--seed": "1", "--count": "200000", "--args": "number", "--work": os.path.join(HERE, "..", "out", "number"), "--show": "12", "--only": ""}
    pos = []
    i = 0
    while i < len(argv):
        if argv[i] in opts:
            opts[argv[i]] = argv[i + 1]
            i += 2
        else:
            pos.append(argv[i])
            i += 1
    engine, node = pos
    rng = random.Random(int(opts["--seed"]))
    lines = [make_case(rng) for _ in range(int(opts["--count"]))]
    os.makedirs(opts["--work"], exist_ok=True)
    open(os.path.join(opts["--work"], "cases.txt"), "w").write("".join(l + "\n" for l in lines))
    ours, code, err = run([engine] + opts["--args"].split(), lines)
    theirs, ncode, _ = run([node, NODE_SCRIPT], lines)
    if len(ours) != len(lines) or code != 0:
        print("engine gave %d answers for %d cases, exit %d: %s" % (len(ours), len(lines), code, err[-300:]))
        sys.exit(2)
    diffs = [(l, o, t) for l, o, t in zip(lines, ours, theirs) if o != t]
    counts = {}
    bad = {}
    for l, o, t in zip(lines, ours, theirs):
        k = l.split("\t")[0]
        counts[k] = counts.get(k, 0) + 1
        if o != t:
            bad[k] = bad.get(k, 0) + 1
    print("%d cases (%s)" % (len(lines), ", ".join("%s %d" % kv for kv in sorted(counts.items()))))
    print("%d differences%s" % (len(diffs), (" (" + ", ".join("%s %d" % kv for kv in sorted(bad.items())) + ")") if bad else ""))
    shown = [d for d in diffs if not opts["--only"] or d[0].startswith(opts["--only"] + "\t")]
    for l, o, t in shown[: int(opts["--show"])]:
        print("  case %r\n    engine: %s\n    node:   %s" % (l[:160], o[:100], t[:100]))
    sys.exit(1 if diffs else 0)


main()
