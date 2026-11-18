#!/usr/bin/env python3
"""hotlines.py <lines file> <nsolves> <min Ir per solve>: lines of boxlp.rs with Ir/solve and Bcm/solve from a callgrind_annotate --show=Ir,Bcm output."""
import re, sys
f, n, thr = sys.argv[1], int(sys.argv[2]), float(sys.argv[3])
row = re.compile(r"^\s*([\d,.]+)(?: \(\s*[\d.]+%\))?\s+([\d,.]+)(?: \(\s*[\d.]+%\))?\s{1,3}(.*)$")
num = lambda s: 0 if s == "." else int(s.replace(",", ""))
on, ln, tot = False, 0, [0, 0]
for line in open(f):
    if line.startswith("-- User-annotated source:") or line.startswith("-- Auto-annotated source:"):
        on = line.strip().endswith("boxlp.rs"); continue
    if not on: continue
    m = re.match(r"^-- line (\d+) ---", line)
    if m: ln = int(m.group(1)); continue
    m = row.match(line)
    if m:
        ir, bm = num(m.group(1)) / n, num(m.group(2)) / n
        tot[0] += ir; tot[1] += bm
        if ir >= thr: print(f"{ln:5d} {ir:10.0f} {bm:7.0f}  {m.group(3)[:130]}")
    ln += 1
print("boxlp.rs total Ir/solve %.0f Bcm/solve %.0f" % tuple(tot))
