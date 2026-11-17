#!/usr/bin/env python3
# analyze_time.py <outdir>  -> markdown table: per problem and pair, median over alternations of t(A)/t(B), range, tasks, regions.
import glob, json, statistics, sys
from collections import defaultdict

d = defaultdict(list)
for f in sorted(glob.glob(sys.argv[1] + "/*.json")):
    r = json.load(open(f))
    a, b = r["entries"]
    ra, rb = r["res"][a], r["res"][b]
    d[(r["problem"], a, b)].append((ra["ms"], rb["ms"], ra["regions"], rb["regions"], r["node"], ra["dep"], rb["dep"]))
probs = []
for k in d:
    if k[0] not in probs:
        probs.append(k[0])
order = ["pop_014", "pop_009", "pop_021", "rand_t8_x5_m20_s1", "masses4_N3"]
print("| problem | A | B | tasks | median A ms | median B ms | median A/B | min | max | regions A / B | removed (dep=1 entries) |")
print("|---|---|---|--:|--:|--:|--:|--:|--:|---|---|")
for p in order:
    for k in d:
        if k[0] != p:
            continue
        rows = [x for x in d[k] if x[0] and x[1]]
        if not rows:
            print(f"| {p} | {k[1]} | {k[2]} | 0 | | | | | | | timeout |")
            continue
        rat = [x[0] / x[1] for x in rows]
        dep = sorted({(x[5] or x[6] or "").split(" rows")[0] for x in rows if (x[5] or x[6])})
        print(f"| {p} | {k[1]} | {k[2]} | {len(rows)} | {statistics.median(x[0] for x in rows):.3f} | {statistics.median(x[1] for x in rows):.3f} | {statistics.median(rat):.3f} | {min(rat):.3f} | {max(rat):.3f} | {rows[0][2]} / {rows[0][3]} | {'; '.join(dep)} |")
