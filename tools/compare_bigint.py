#!/usr/bin/env python3
# Copyright 2026 olivetty (https://github.com/olivetty)
# SPDX-License-Identifier: MIT
"""Compares this crate's BigInt with Node's, on random cases.

    python3 -I tools/compare_bigint.py ENGINE NODE [--seed N] [--count N] [--args ARGS] [--work DIR]

Each case is a line `op TAB a TAB b` (the operations of tools/node_bigint.js); Node and `ENGINE bigint` each
answer every line, and a case is a difference when the answers are not the same text. The answer is a decimal string,
`E` (the operation throws), `S` (a string that is no BigInt) or `U` (a comparison with NaN). Numbers go up to some
thousands of bits, with the edges that matter to the code: around powers of two and of 2^64, all ones, the limits of
a float. 
"""
import os
import random
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
NODE_SCRIPT = os.path.join(HERE, "node_bigint.js")


def edge_values(rng):
    """A number with a bit length from a set of interesting ones, an edge or a random one."""
    kinds = ["zero", "small", "pow2", "pow2m1", "pow2p1", "rand", "randbig", "allones64", "limbs"]
    kind = rng.choice(kinds)
    if kind == "zero":
        v = 0
    elif kind == "small":
        v = rng.randint(0, 300)
    elif kind in ("pow2", "pow2m1", "pow2p1"):
        k = rng.choice([1, 2, 31, 32, 33, 52, 53, 54, 63, 64, 65, 127, 128, 129, 191, 192, 193, 255, 256, 257, 511, 512, 1000, 1023, 1024, 1025, rng.randint(1, 2200)])
        v = (1 << k) + {"pow2": 0, "pow2m1": -1, "pow2p1": 1}[kind]
    elif kind == "rand":
        v = rng.getrandbits(rng.randint(1, 200))
    elif kind == "randbig":
        v = rng.getrandbits(rng.randint(200, 4000))
    elif kind == "allones64":
        v = (1 << (64 * rng.randint(1, 5))) - 1
    else:
        v = sum(rng.choice([0, 1, (1 << 64) - 1, (1 << 63), rng.getrandbits(64)]) << (64 * i) for i in range(rng.randint(1, 5)))
    return -v if rng.random() < 0.4 else v


def float_bits(rng):
    kind = rng.choice(["int", "frac", "huge", "sub", "rand", "special", "near"])
    import struct
    if kind == "int":
        x = float(rng.choice([rng.randint(-10**6, 10**6), 2**53, 2**53 + 2, -(2**63), 2**64, 2**100, rng.getrandbits(80)]))
    elif kind == "frac":
        x = rng.uniform(-1000, 1000)
    elif kind == "huge":
        x = float(rng.getrandbits(rng.randint(60, 1023))) * rng.choice([1, -1])
    elif kind == "sub":
        x = 5e-324 * rng.randint(1, 1000)
    elif kind == "special":
        x = rng.choice([float("inf"), float("-inf"), float("nan"), 0.0, -0.0, 1.7976931348623157e308, 1.5, -1.5])
    elif kind == "near":
        x = float(rng.getrandbits(rng.randint(53, 80)))
    else:
        return "%016x" % rng.getrandbits(64)
    return "%016x" % struct.unpack(">Q", struct.pack(">d", x))[0]


def strings(rng):
    pieces = ["", " ", "\t", "\n", "\u00a0", "\u3000", "\ufeff", "+", "-", "0x", "0X", "0o", "0b", "1", "7", "9", "a", "F", "n", ".", "e", "_", "\u0661", "00", "12345678901234567890123"]
    s = "".join(rng.choice(pieces) for _ in range(rng.randint(0, 6)))
    if rng.random() < 0.5:
        s = rng.choice(["", " ", "0x", "0b", "0o", "+", "-"]) + str(rng.getrandbits(rng.randint(1, 100)))
    if rng.random() < 0.3:
        s = rng.choice(["0x", "0X", "0b", "0o"]) + format(rng.getrandbits(rng.randint(1, 200)), rng.choice(["x", "X"]) if "x" in s.lower() else "b" if "b" in s else "o")
    return ",".join(str(u) for u in s.encode("utf-16-le")[0::2]) if False else ",".join(str(int.from_bytes(s.encode("utf-16-le")[i:i + 2], "little")) for i in range(0, len(s.encode("utf-16-le")), 2))


def make_case(rng):
    op = rng.choice(["add", "sub", "mul", "div", "rem", "pow", "shl", "shr", "and", "or", "xor", "not", "neg", "cmp", "cmpnum", "tonum", "fromnum", "tostr", "parse", "asint", "asuint"] + ["add", "mul", "div", "rem", "tostr", "tonum", "cmp"])
    a, b = edge_values(rng), edge_values(rng)
    if op == "pow":
        a = rng.choice([a % (1 << rng.randint(1, 300)) * rng.choice([1, -1]), rng.randint(-5, 5)])
        b = rng.choice([rng.randint(-3, 40), rng.randint(0, 5)])
    elif op in ("shl", "shr"):
        b = rng.choice([rng.randint(-300, 300), rng.randint(-70, 70), 0, 64, -64, 128])
    elif op == "tostr":
        return "tostr\t%d\t%d" % (a, rng.randint(2, 36))
    elif op in ("asint", "asuint"):
        b = rng.choice([rng.randint(0, 300), 0, 1, 63, 64, 65, 127, 128, 129])
    elif op in ("cmpnum", ):
        return "cmpnum\t%d\t%s" % (a, float_bits(rng))
    elif op == "fromnum":
        return "fromnum\t%s\t" % float_bits(rng)
    elif op == "parse":
        return "parse\t%s\t" % strings(rng)
    elif op in ("not", "neg", "tonum"):
        return "%s\t%d\t" % (op, a)
    return "%s\t%d\t%d" % (op, a, b)


def run(cmd, lines):
    p = subprocess.run(cmd, input="".join(l + "\n" for l in lines), capture_output=True, text=True, preexec_fn=lambda: __import__("resource").setrlimit(__import__("resource").RLIMIT_CORE, (0, 0)))
    out = p.stdout.split("\n")
    if out and out[-1] == "":
        out.pop()
    return out, p.returncode, p.stderr


def main():
    argv = sys.argv[1:]
    opts = {"--seed": "1", "--count": "200000", "--args": "bigint", "--work": os.path.join(HERE, "..", "out", "bigint")}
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
    cmd = [engine] + opts["--args"].split()
    ours, code, err = run(cmd, lines)
    theirs, ncode, _ = run([node, NODE_SCRIPT], lines)
    if len(ours) != len(lines) or code != 0:
        print("engine gave %d answers for %d cases, exit %d: %s" % (len(ours), len(lines), code, err[-300:]))
        sys.exit(2)
    diffs = [(l, o, t) for l, o, t in zip(lines, ours, theirs) if o != t]
    counts = {}
    for l in lines:
        counts[l.split("\t")[0]] = counts.get(l.split("\t")[0], 0) + 1
    print("%d cases (%s)" % (len(lines), ", ".join("%s %d" % kv for kv in sorted(counts.items()))))
    print("%d differences" % len(diffs))
    for l, o, t in diffs[:12]:
        print("  case %r\n    engine: %s\n    node:   %s" % (l[:200], o[:120], t[:120]))
    sys.exit(1 if diffs else 0)


main()
