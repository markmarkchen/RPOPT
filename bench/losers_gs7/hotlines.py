#!/usr/bin/env python3
"""Hot source lines of one annotated profile. Usage: hotlines.py <lines file> <source file name> <min Ir per solve> <n solves>
Prints: line number, Ir/solve, Bcm/solve, D1mr/solve, source text (Ir, Bcm and D1mr from the cache-simulated callgrind run)."""
import re, sys
f, src, thr, n = sys.argv[1], sys.argv[2], float(sys.argv[3]), int(sys.argv[4])
row = re.compile(r"^\s*([\d,.]+)(?: \(\s*[\d.]+%\))?\s+([\d,.]+)(?: \(\s*[\d.]+%\))?\s+([\d,.]+)(?: \(\s*[\d.]+%\))?\s{1,3}(.*)$")
num = lambda s: 0 if s == "." else int(s.replace(",", ""))
on, ln = False, 0
import gzip
for line in (gzip.open(f, "rt") if f.endswith(".gz") else open(f)):
    if line.startswith("-- User-annotated source:") or line.startswith("-- Auto-annotated source:"):
        on = line.strip().endswith("/" + src)
        continue
    if not on:
        continue
    m = re.match(r"^-- line (\d+) ---", line)
    if m:
        ln = int(m.group(1))
        continue
    m = row.match(line)
    if m:
        ir = num(m.group(1)) / n
        if ir >= thr:
            print(f"{ln:5d} {ir:10.0f} {num(m.group(2))/n:7.0f} {num(m.group(3))/n:7.0f}  {m.group(4)[:140]}")
    ln += 1
