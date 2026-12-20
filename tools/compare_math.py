#!/usr/bin/env python3
# Copyright 2026 olivetty (https://github.com/olivetty)
# SPDX-License-Identifier: MIT
"""Compares this crate's Math with Node's, on random floats.

    python3 -I tools/compare_math.py ENGINE NODE [--seed N] [--count N] [--args ARGS] [--work DIR] [--show N]

Each case is a line `op TAB a TAB b` (the operations of tools/node_math.js, floats as the 16 digits of their bits).
Two kinds of function are told apart:

  exact      round, sign, trunc, ceil, floor, fround, f16round, clz32, imul, max, min, hypot, sqrt, abs: the language
             fixes every bit (for hypot, V8's order of operations, which Node shares), so any difference is a failure.
  elementary sin, cos, exp, log, pow (whose special cases, where JavaScript differs from C, give NaN or 1 and are the
             same in every engine) and the rest: the language lets each engine approximate. V8 has its own fdlibm; this crate
             uses the platform's (Rust's f64 methods). A case is the same when the bits are the same, "near" when they are one or two units in the
             last place apart, and a failure when more, or when one answer is NaN, an infinity or a zero and the other is
             not (or the sign of a zero differs): those are the same in every engine.

The report gives, for each elementary function, how many cases were the same, 1 ulp apart, 2 ulp apart. 
"""
import math
import os
import random
import struct
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
NODE_SCRIPT = os.path.join(HERE, "node_math.js")
EXACT = {"round", "sign", "trunc", "ceil", "floor", "fround", "f16round", "clz32", "imul", "max", "min", "hypot", "sqrt", "abs"}
ONE = ["abs", "acos", "acosh", "asin", "asinh", "atan", "atanh", "cbrt", "ceil", "clz32", "cos", "cosh", "exp", "expm1", "f16round", "floor", "fround", "log", "log1p", "log10", "log2", "round", "sign", "sin", "sinh", "sqrt", "tan", "tanh", "trunc"]
TWO = ["atan2", "imul", "pow"]
MANY = ["max", "min", "hypot"]
SPECIAL = [0.0, -0.0, 1.0, -1.0, float("inf"), float("-inf"), float("nan"), 0.5, -0.5, 2.0, 1e-300, -1e-300, 5e-324, -5e-324, 1e300, -1e300, 1.7976931348623157e308, math.pi, -math.pi, math.pi / 2, math.e, 709.782712893384, -745.1332191019412, 710.0, 1e22, 4294967295.0, 4294967296.0, 2147483648.0, 65504.0, 65520.0, 1e-8, 2.0 ** -25, 4503599627370497.0]


def bits_of(x):
    return struct.unpack(">Q", struct.pack(">d", x))[0]


def float_of(bits):
    return struct.unpack(">d", struct.pack(">Q", bits))[0]


def hexf(x):
    return "%016x" % bits_of(x)


def random_float(rng, op=None):
    kind = rng.choice(["bits", "unit", "small", "mid", "int", "special", "half", "near", "wide"])
    if kind == "bits":
        return float_of(rng.getrandbits(64))
    if kind == "unit":
        return rng.uniform(-1.0, 1.0)
    if kind == "small":
        return rng.uniform(-1, 1) * 10.0 ** rng.randint(-20, -1)
    if kind == "mid":
        return rng.uniform(-50, 50)
    if kind == "int":
        return float(rng.randint(-2 ** 33, 2 ** 33))
    if kind == "special":
        return rng.choice(SPECIAL)
    if kind == "half":
        return rng.randint(-2000, 2000) / rng.choice([2, 4, 8, 1])
    if kind == "near":
        base = rng.choice(SPECIAL)
        if base != base or base in (float("inf"), float("-inf")):
            return base
        b = bits_of(base) + rng.choice([-2, -1, 1, 2])
        return float_of(b & 0xFFFFFFFFFFFFFFFF)
    return rng.uniform(-1, 1) * 10.0 ** rng.randint(-5, 25)


def make_case(rng):
    op = rng.choice(ONE + ONE + TWO + MANY)
    if op in ONE:
        return "%s\t%s\t" % (op, hexf(random_float(rng)))
    if op in TWO:
        if op == "pow":
            a = rng.choice([random_float(rng), rng.uniform(0, 10), rng.choice([1.0, -1.0, 0.0, -0.0, 2.0, 10.0, float("inf"), float("-inf"), float("nan")])])
            b = rng.choice([random_float(rng), rng.uniform(-30, 30), float(rng.randint(-40, 40)), rng.choice([float("inf"), float("-inf"), float("nan"), 0.0, -0.0, 0.5, -0.5, 1.0, -1.0])])
            return "pow\t%s\t%s" % (hexf(a), hexf(b))
        return "%s\t%s\t%s" % (op, hexf(random_float(rng)), hexf(random_float(rng)))
    n = rng.choice([0, 1, 2, 2, 3, 4, 7])
    return "%s\t%s\t" % (op, ",".join(hexf(random_float(rng)) for _ in range(n)))


def run(cmd, lines):
    p = subprocess.run(cmd, input="".join(l + "\n" for l in lines), capture_output=True, text=True, preexec_fn=lambda: __import__("resource").setrlimit(__import__("resource").RLIMIT_CORE, (0, 0)))
    out = p.stdout.split("\n")
    if out and out[-1] == "":
        out.pop()
    return out, p.returncode, p.stderr


def ulps(a, b):
    """The distance in floats between two finite numbers of the same sign (a large number if the signs differ)."""
    x, y = int(a, 16), int(b, 16)
    if (x >> 63) != (y >> 63):
        return 1 << 60
    return abs((x & 0x7FFFFFFFFFFFFFFF) - (y & 0x7FFFFFFFFFFFFFFF))


def klass(h):
    v = int(h, 16)
    exp = (v >> 52) & 0x7FF
    mant = v & ((1 << 52) - 1)
    if exp == 0x7FF:
        return "nan" if mant else "inf" + ("-" if v >> 63 else "+")
    if exp == 0 and mant == 0:
        return "zero" + ("-" if v >> 63 else "+")
    return "num"


def main():
    argv = sys.argv[1:]
    opts = {"--seed": "1", "--count": "200000", "--args": "math", "--work": os.path.join(HERE, "..", "out", "math"), "--show": "10"}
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
    failures = []
    stats = {}
    for l, o, t in zip(lines, ours, theirs):
        op = l.split("\t")[0]
        s = stats.setdefault(op, [0, 0, 0, 0, 0])  # cases, same, 1 ulp, 2 ulp, failures
        s[0] += 1
        if o == t:
            s[1] += 1
            continue
        if op in EXACT:
            s[4] += 1
            failures.append((l, o, t, "exact"))
            continue
        if klass(o) != "num" or klass(t) != "num":
            s[4] += 1
            failures.append((l, o, t, "special %s vs %s" % (klass(o), klass(t))))
            continue
        d = ulps(o, t)
        if d == 1:
            s[2] += 1
        elif d == 2:
            s[3] += 1
        else:
            s[4] += 1
            failures.append((l, o, t, "%d ulp" % d))
    print("%d cases" % len(lines))
    print("%-9s %8s %8s %8s %8s %8s" % ("function", "cases", "same", "1 ulp", "2 ulp", "failed"))
    for op in sorted(stats):
        c, same, u1, u2, bad = stats[op]
        print("%-9s %8d %8d %8d %8d %8d%s" % (op, c, same, u1, u2, bad, "" if op not in EXACT else "   (exact)"))
    print("%d failures" % len(failures))
    for l, o, t, why in failures[: int(opts["--show"])]:
        print("  case %r  (%s)\n    engine: %s\n    node:   %s" % (l[:160], why, o, t))
    sys.exit(1 if failures else 0)


main()
