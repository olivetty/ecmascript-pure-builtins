#!/usr/bin/env python3
# Copyright 2026 olivetty (https://github.com/olivetty)
# SPDX-License-Identifier: MIT
"""Compares this crate's Date with Node's, on random strings and time values.

    python3 -I tools/compare_date.py ENGINE NODE [--seed N] [--count N] [--args ARGS] [--work DIR] [--show N]

Each case is a line `op TAB a TAB b` (tools/node_date.js, which Node runs with TZ=UTC: the crate's local time is UTC).
`parse` is `Date.parse` of a string given as units; `iso`, `str`, `date`, `time`, `utcs` and `fields` write a time value
(its 16 hexadecimal digits) as `toISOString`, `toString` and the like, or as its UTC fields; `utc` is `Date.UTC` of a list
of floats. A case is a difference when the answers are not the same text. The strings for `parse` are the formats that
pages write (ISO with every shortening and zone, RFC 2822, what `toString` writes, American and European numeric dates,
month names, AM and PM, zone names and offsets) and random sequences of their pieces, and then each with one or two edits
so that most of the refusals are one character from being right; there are digits past nine, NUL, and characters that
are not ASCII. 
"""
import os
import random
import struct
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
NODE_SCRIPT = os.path.join(HERE, "node_date.js")
MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"]
LONG_MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"]
DAYS = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"]
LONG_DAYS = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"]
ZONES = ["GMT", "UTC", "UT", "Z", "z", "EST", "EDT", "CST", "CDT", "MST", "MDT", "PST", "PDT", "gmt", "utc", "CET", "BST", "Q", "AM", "PM", "am", "pm", "a.m.", "T", "t"]
SYMBOLS = [":", "-", "+", ".", "/", ",", "(", ")", " ", "  ", "\t", "\n", "::", "..", "--", "(comment)", "(a(b)c)", "\u00a0", "\u2028", "\ufeff", "\u3000", "\x00", "é", "\u4e2d", "'", ";", "@", "#"]


def bits_of(x):
    return struct.unpack(">Q", struct.pack(">d", x))[0]


def float_of(bits):
    return struct.unpack(">d", struct.pack(">Q", bits))[0]


def hexf(x):
    return "%016x" % bits_of(x)


def csv(s):
    b = s.encode("utf-16-le", "surrogatepass")
    return ",".join(str(int.from_bytes(b[i:i + 2], "little")) for i in range(0, len(b), 2))


def num(rng, lo, hi, width=None):
    v = rng.randint(lo, hi)
    return str(v).zfill(width) if width else str(v)


def iso(rng):
    year = rng.choice([num(rng, 1900, 2100, 4), num(rng, 0, 9999, 4), num(rng, 0, 99, 4), rng.choice(["+", "-"]) + num(rng, 0, 999999, 6), "-000000", "+275760", "-271821", "+275761", str(rng.randint(1, 99999))])
    s = year
    if rng.random() < 0.85:
        s += "-" + num(rng, 0, 13, 2)
        if rng.random() < 0.8:
            s += "-" + num(rng, 0, 32, 2)
    if rng.random() < 0.7:
        s += rng.choice(["T", "T", "T", "t", " "]) + num(rng, 0, 25, 2) + ":" + num(rng, 0, 60, 2)
        if rng.random() < 0.7:
            s += ":" + num(rng, 0, 60, 2)
            if rng.random() < 0.6:
                s += "." + num(rng, 0, 10 ** rng.randint(1, 12) - 1, rng.choice([None, 1, 2, 3, 4, 6, 9]))
        s += rng.choice(["", "", "Z", "z", "+" + num(rng, 0, 24, 2) + ":" + num(rng, 0, 59, 2), "-" + num(rng, 0, 24, 2) + ":" + num(rng, 0, 59, 2), "+" + num(rng, 0, 2400, 4), "-" + num(rng, 0, 2400, 4), "+" + num(rng, 0, 24, 2), " GMT", " UTC+1"])
    return s


def rfc(rng):
    day = rng.choice(DAYS + LONG_DAYS + [""])
    s = (day + rng.choice([", ", " ", ","]) if day else "") + num(rng, 0, 32, rng.choice([None, 2])) + rng.choice([" ", "-", " "]) + rng.choice(MONTHS + LONG_MONTHS + [m.lower() for m in MONTHS] + [m.upper() for m in MONTHS]) + rng.choice([" ", "-"]) + rng.choice([num(rng, 1900, 2100), num(rng, 0, 99, 2)])
    if rng.random() < 0.8:
        s += " " + num(rng, 0, 25, 2) + ":" + num(rng, 0, 60, 2)
        if rng.random() < 0.8:
            s += ":" + num(rng, 0, 60, 2)
        s += rng.choice(["", " GMT", " UTC", " Z", " EST", " PDT", " +0100", " -0800", " +01:00", "+0530", " GMT+0200", " GMT-8", " UT", " (Central European Time)", " +1", " -12345"])
    return s


def tostring(rng):
    s = "%s %s %s %s" % (rng.choice(DAYS), rng.choice(MONTHS), num(rng, 0, 32, 2), rng.choice([num(rng, 1000, 2100, 4), "-" + num(rng, 1, 9999, 4), num(rng, 0, 99, 2), "275760", "10000"]))
    if rng.random() < 0.8:
        s += " %s:%s:%s" % (num(rng, 0, 25, 2), num(rng, 0, 60, 2), num(rng, 0, 60, 2))
        s += rng.choice([" GMT+0000", " GMT-0500", " GMT+0530", " GMT", " GMT+00:00", "", " UTC", " GMT+01"])
        s += rng.choice(["", " (Coordinated Universal Time)", " (Central European Standard Time)", " (a (nested) name)", " (unclosed"])
    return s


def numeric(rng):
    a, b, c = num(rng, 0, 32), num(rng, 0, 32), rng.choice([num(rng, 0, 99, 2), num(rng, 1000, 2100), num(rng, 0, 3000)])
    sep = rng.choice(["/", "/", "-", ".", " "])
    s = rng.choice([a + sep + b + sep + c, c + sep + a + sep + b, a + sep + b, a + "/" + b + "/" + c])
    if rng.random() < 0.6:
        s += rng.choice([" ", ", ", "T", " at "]) + num(rng, 0, 25) + ":" + num(rng, 0, 60, 2)
        if rng.random() < 0.5:
            s += ":" + num(rng, 0, 60, 2)
            if rng.random() < 0.4:
                s += rng.choice([".", ":"]) + num(rng, 0, 9999)
        s += rng.choice(["", " AM", " PM", "am", "pm", " a.m.", " EST", " PST", " Z", "Z", " GMT", " +0200"])
    return s


def worded(rng):
    month = rng.choice(MONTHS + LONG_MONTHS)
    parts = [month, num(rng, 0, 32), rng.choice([num(rng, 1900, 2100), num(rng, 0, 99, 2)])]
    if rng.random() < 0.5:
        parts[0], parts[1] = parts[1], parts[0]
    s = rng.choice([" ", ", ", "-", " "]).join(parts)
    if rng.random() < 0.5:
        s = rng.choice(DAYS + LONG_DAYS) + rng.choice([" ", ", "]) + s
    if rng.random() < 0.6:
        s += " " + num(rng, 0, 25) + ":" + num(rng, 0, 60, 2) + rng.choice(["", ":" + num(rng, 0, 60, 2), ":" + num(rng, 0, 60, 2) + "." + num(rng, 0, 999, 3)]) + rng.choice(["", " AM", " PM", " pm", " EST", " GMT+1", " UTC-0700", " Z"])
    return s


def soup(rng):
    pieces = []
    for _ in range(rng.randint(1, 12)):
        k = rng.random()
        if k < 0.3:
            pieces.append(rng.choice([num(rng, 0, 99), num(rng, 0, 99, 2), num(rng, 0, 9999), num(rng, 0, 10 ** rng.randint(1, 14)), "0", "00", "000"]))
        elif k < 0.45:
            pieces.append(rng.choice(MONTHS + LONG_MONTHS + DAYS + LONG_DAYS))
        elif k < 0.6:
            pieces.append(rng.choice(ZONES))
        else:
            pieces.append(rng.choice(SYMBOLS))
    return rng.choice(["", " "]).join(pieces)


def mutate(rng, text):
    s = list(text)
    for _ in range(rng.choice([1, 1, 2])):
        if not s:
            s = [rng.choice("0123-:T ")]
            continue
        i = rng.randrange(len(s))
        r = rng.random()
        if r < 0.35:
            del s[i]
        elif r < 0.7:
            s.insert(i, rng.choice(list("0123456789:-+./, TZ()AMPapm") + ["\x00", "\u00a0", "é"]))
        else:
            j = rng.randrange(len(s))
            s[i], s[j] = s[j], s[i]
    return "".join(s)


def random_time(rng):
    kind = rng.choice(["wide", "recent", "epoch", "edge", "leap", "int", "bits", "neg"])
    if kind == "wide":
        return float(rng.randint(-8640000000000000, 8640000000000000))
    if kind == "recent":
        return float(rng.randint(-2 * 10 ** 12, 4 * 10 ** 12))
    if kind == "epoch":
        return float(rng.randint(-10 ** 9, 10 ** 9))
    if kind == "edge":
        return rng.choice([8.64e15, -8.64e15, 8.64e15 + 1, -8.64e15 - 1, 0.0, -0.0, 1.0, -1.0, 86399999.0, 86400000.0, -86400000.0, float("nan"), float("inf"), 951782400000.0, 951868800000.0, 4107542400000.0, -62198755200000.0, -62167219200000.0, -62167219200001.0, 253402300799999.0, 253402300800000.0, 8.64e15 - 86400000])
    if kind == "leap":
        y = rng.choice([1600, 1700, 1800, 1900, 2000, 2100, 2400, 1996, 2004, -4, 0, 4, 100, 400])
        return float(((y - 1970) * 365 + (y - 1969) // 4 - (y - 1901) // 100 + (y - 1601) // 400 + rng.choice([58, 59, 60, 365, 364, -1, 0])) * 86400000 + rng.randint(0, 86399999))
    if kind == "int":
        return float(rng.randint(-10 ** 15, 10 ** 15))
    if kind == "neg":
        return float(-rng.randint(0, 10 ** 14))
    return float_of(rng.getrandbits(64))


def make_case(rng):
    op = rng.choice(["parse"] * 8 + ["iso", "str", "date", "time", "utcs", "fields", "fields", "utc", "utc"])
    if op == "parse":
        maker = rng.choice([iso, iso, iso, rfc, rfc, tostring, tostring, numeric, numeric, worded, worded, soup])
        text = maker(rng)
        if rng.random() < 0.35:
            text = mutate(rng, text)
        if rng.random() < 0.1:
            text = rng.choice(["  ", "\t", "\n"]) + text + rng.choice(["  ", "\n", " \u00a0"])
        return "parse\t%s\t" % csv(text)
    if op == "utc":
        n = rng.choice([0, 1, 1, 2, 3, 4, 5, 6, 7, 8])
        args = []
        for i in range(n):
            if i == 0:
                args.append(rng.choice([float(rng.randint(-5, 120)), float(rng.randint(1800, 2200)), float(rng.randint(-300000, 300000)), float("nan"), 1e7, -1e7, 275760.0, 1e6 + 1, 0.5, 99.9, -0.5, 1e300]))
            elif i == 1:
                args.append(rng.choice([float(rng.randint(0, 11)), float(rng.randint(-30, 30)), float(rng.randint(-10 ** 7 - 2, 10 ** 7 + 2)), 11.9, -0.5, 1e10, float("inf")]))
            elif i == 2:
                args.append(rng.choice([float(rng.randint(1, 31)), float(rng.randint(-100, 400)), 0.0, 1.5, -1.0, float(rng.randint(-10 ** 9, 10 ** 9)), float("nan")]))
            else:
                args.append(rng.choice([float(rng.randint(0, 59)), float(rng.randint(-100, 3000)), 24.0, 1e10, -1.0, 0.5, float("nan"), float(rng.randint(-10 ** 12, 10 ** 12))]))
        return "utc\t%s\t" % ",".join(hexf(a) for a in args)
    return "%s\t%s\t" % (op, hexf(random_time(rng)))


def run(cmd, lines, env=None):
    p = subprocess.run(cmd, input="".join(l + "\n" for l in lines), capture_output=True, text=True, env=env, preexec_fn=lambda: __import__("resource").setrlimit(__import__("resource").RLIMIT_CORE, (0, 0)))
    out = p.stdout.split("\n")
    if out and out[-1] == "":
        out.pop()
    return out, p.returncode, p.stderr


def show(csv_text):
    try:
        return repr("".join(chr(int(x)) for x in csv_text.split(",") if x))[:100]
    except ValueError:
        return csv_text[:100]


def main():
    argv = sys.argv[1:]
    opts = {"--seed": "1", "--count": "200000", "--args": "date", "--work": os.path.join(HERE, "..", "out", "date"), "--show": "10"}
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
    env = dict(os.environ)
    env["TZ"] = "UTC"
    ours, code, err = run([engine] + opts["--args"].split(), lines, env)
    theirs, ncode, _ = run([node, NODE_SCRIPT], lines, env)
    if len(ours) != len(lines) or code != 0:
        print("engine gave %d answers for %d cases, exit %d: %s" % (len(ours), len(lines), code, err[-300:]))
        sys.exit(2)
    diffs = [(l, o, t) for l, o, t in zip(lines, ours, theirs) if o != t]
    counts, bad, valid = {}, {}, 0
    for l, o, t in zip(lines, ours, theirs):
        k = l.split("\t")[0]
        counts[k] = counts.get(k, 0) + 1
        if k == "parse" and t != "NaN":
            valid += 1
        if o != t:
            bad[k] = bad.get(k, 0) + 1
    print("%d cases (%s); %d of the %d strings are dates" % (len(lines), ", ".join("%s %d" % kv for kv in sorted(counts.items())), valid, counts.get("parse", 0)))
    print("%d differences%s" % (len(diffs), (" (" + ", ".join("%s %d" % kv for kv in sorted(bad.items())) + ")") if bad else ""))
    for l, o, t in diffs[: int(opts["--show"])]:
        parts = l.split("\t")
        print("  %s %s\n    engine: %s\n    node:   %s" % (parts[0], show(parts[1]) if parts[0] == "parse" else parts[1], o[:100], t[:100]))
    sys.exit(1 if diffs else 0)


main()
