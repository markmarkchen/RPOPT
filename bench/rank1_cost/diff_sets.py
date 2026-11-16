#!/usr/bin/env python3
"""Compare two output directories of sets_task / scale_task: sorted active sets (the .sets files) and the region_hash line (rows rounded to 1e-6).
usage: diff_sets.py <dirA> <dirB>      (python 3.6 compatible)"""
import os, sys, re

a, b = sys.argv[1], sys.argv[2]
names = sorted(f[:-5] for f in os.listdir(a) if f.endswith(".sets"))
same = 0
bad = []
rows_diff = []
missing = []
for n in names:
    pa, pb = os.path.join(a, n + ".sets"), os.path.join(b, n + ".sets")
    if not os.path.exists(pb):
        missing.append(n)
        continue
    sa = set(open(pa).read().split("\n")) - {""}
    sb = set(open(pb).read().split("\n")) - {""}
    if sa != sb:
        bad.append((n, len(sb - sa), len(sa - sb)))
        continue
    same += 1
    oa, ob = os.path.join(a, n + ".out"), os.path.join(b, n + ".out")
    if os.path.exists(oa) and os.path.exists(ob):
        la = open(oa).read().strip().split("\n")[-1]
        lb = open(ob).read().strip().split("\n")[-1]
        # the hash line may carry a time field: compare the part before it
        ka = re.sub(r" solve_s \S+", "", la)
        kb = re.sub(r" solve_s \S+", "", lb)
        if ka != kb:
            rows_diff.append(n)
print("problems", len(names), "sets identical", same, "sets differ", len(bad), "missing", len(missing))
for x in bad:
    print("DIFF", x)
for x in missing:
    print("MISSING", x)
print("identical sets but different hash line:", len(rows_diff), rows_diff[:20])
