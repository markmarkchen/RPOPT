#!/usr/bin/env python3
"""counts_analyze.py <out/counts dir> <man_counts.txt>: per problem with nt >= 6, the builds (region_calls), the mean live rows per build over nt,
and the builds with live < T*nt for T in 3.667, 4.5, 6 (degen_profile counters lt_*, counted with the skip off)."""
import json, os, sys
d, man = sys.argv[1:3]
rows = []
for l in open(man):
    p = l.split()[0]
    n = os.path.basename(p)[:-5]
    f = "%s/%s.T0.txt" % (d, n)
    if not os.path.exists(f):
        rows.append((n, None))
        continue
    j = json.loads(open(f).read().strip().split("\n")[-1])
    nt = len(json.load(open(p))["A_t"][0])
    pr = j["prof"]
    st = pr["bk_stride"]
    ns = len(pr["sub_names"])
    cn = pr["c_names"]
    tot = {c: 0 for c in cn}
    for b in range(len(pr["bk"]) // st):
        v = pr["bk"][b * st:(b + 1) * st]
        for i, c in enumerate(cn):
            tot[c] += v[3 + 3 * ns + i]
    rows.append((n, dict(nt=nt, regions=j["regions"], calls=tot["region_calls"], live=tot["live_rows"], t1=tot["lt_3.667"], t2=tot["lt_4.5"], t3=tot["lt_6"])))
print("| problem | nt | regions | builds | live rows / build / nt | live < 3.667 nt | < 4.5 nt | < 6 nt |")
print("|---|---|---|---|---|---|---|---|")
for n, r in rows:
    if r is None:
        print("| %s | missing |" % n)
        continue
    if r["nt"] < 6 or r["calls"] == 0:
        continue
    c = r["calls"]
    print("| %s | %d | %d | %d | %.2f | %d (%.0f%%) | %d (%.0f%%) | %d (%.0f%%) |" % (n, r["nt"], r["regions"], c, r["live"] / c / r["nt"], r["t1"], 100.0 * r["t1"] / c, r["t2"], 100.0 * r["t2"] / c, r["t3"], 100.0 * r["t3"] / c))
