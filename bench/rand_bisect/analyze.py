#!/usr/bin/env python3
"""analyze.py <dir of per-task json>: per problem, median (min, max) of label/A over the alternations, plus nodes, loads and region counts."""
import glob, json, statistics as st, sys, collections
recs = [json.load(open(f)) for f in sorted(glob.glob(sys.argv[1] + "/*.json"))]
by = collections.defaultdict(list)
for r in recs:
    by[r["name"]].append(r)
labels = ["A#2", "A2", "B", "C", "D", "D_noskip", "D_nothin"]
order = ["rand_t10_x5_m20_s0", "rand_t8_x5_m20_s1", "rand_t8_x6_m18_s0", "rand_t10_x5_m20_s1", "pop_016"]
print("| problem | n | A (s) | " + " | ".join(labels) + " |")
print("|" + "---|" * (len(labels) + 3))
for n in order:
    rs = by.get(n, [])
    if not rs:
        continue
    a = st.median(r["times"]["A"] for r in rs)
    cells = []
    for l in labels:
        q = [r["times"][l] / r["times"]["A"] for r in rs]
        cells.append("%.3f (%.3f-%.3f)" % (st.median(q), min(q), max(q)))
    print("| %s | %d | %.4g | %s |" % (n, len(rs), a / 1000, " | ".join(cells)))
print()
for n in order:
    rs = by.get(n, [])
    reg = {l: set(r["regions"][l] for r in rs) for l in rs[0]["regions"]} if rs else {}
    print(n, "regions", {l: sorted(v) for l, v in reg.items() if len(v) > 1 or l in ("A", "D")}, "nodes", sorted(set(r["node"] for r in rs)),
          "load0 median %.1f max %.1f" % (st.median(r["load0"] for r in rs), max(r["load0"] for r in rs)))
