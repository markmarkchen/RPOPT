#!/usr/bin/env python3
# sweep_analyze.py <out2 dir> : run from ppopt_rs/. Per problem the medians over tasks of the within-task ratios, and the standing counts.
import glob, json, statistics, sys
from collections import defaultdict
sys.path.insert(0, "bench/dep_rows")
import standing_src as S

D = sys.argv[1]
rat = defaultdict(list)     # (problem, "x/y") -> ratios
tm = defaultdict(list)      # (problem, entry) -> ms
reg = {}
nodes = defaultdict(set)
for f in glob.glob(D + "/*.json"):
    r = json.load(open(f))
    p = r["problem"]
    nodes[p].add(r["node"])
    es = r["entries"]
    for e in es:
        v = r["res"][e]
        if v["ms"]:
            tm[(p, e)].append(v["ms"])
            reg[(p, e.split("#")[0])] = v["regions"]
    for x in es:
        for y in es:
            if x != y and r["res"][x]["ms"] and r["res"][y]["ms"]:
                rat[(p, f"{x}/{y}")].append(r["res"][x]["ms"] / r["res"][y]["ms"])
med = lambda L: statistics.median(L) if L else None
f3 = lambda x: "" if x is None else f"{x:.3f}"
probs = sorted({k[0] for k in rat})
print("| problem | winner | tasks | mplcp ms | regions mplcp off / on | winner regions off / on | A/A | mplcp on/off | winner on/off | mplcp/winner base | (a) fix for mplcp only | (b) fix for both | goal-status ratio |")
print("|---|---|--:|--:|---|---|--:|--:|--:|--:|--:|--:|--:|")
res = {}
for p in probs:
    w = S.out.get(p)
    wl = None
    if w:
        wl = {"parametric_daqp": "d", "graph": "g", "combinatorial": "c", "combinatorial_graph": "h", "geometric": "e"}[w[2]]
    g = lambda k: med(rat.get((p, k)))
    aa = g("m:0#2/m:0")
    m1 = g("m:1/m:0")
    if wl:
        w1 = g(f"{wl}:1/{wl}:0")
        base = g(f"m:0/{wl}:0")
        a = g(f"m:1/{wl}:0")
        b = g(f"m:1/{wl}:1")
        res[p] = (base, a, b)
    else:
        w1 = base = a = b = None
    n = len(rat.get((p, "m:1/m:0"), []))
    wr = f"{reg.get((p, wl + ':0'), '')} / {reg.get((p, wl + ':1'), '')}" if wl else ""
    print(f"| {p} | {w[2] if w else ''} | {n} | {f3(med(tm.get((p, 'm:0'))))} | {reg.get((p, 'm:0'), '')} / {reg.get((p, 'm:1'), '')} | {wr} | {f3(aa)} | {f3(m1)} | {f3(w1)} | {f3(base)} | {f3(a)} | {f3(b)} | {w[4] if w else ''} |")
# standing counts over the 111 problems of the goal-status standing
allr = {p: v[4] for p, v in S.out.items()}
def count(repl):
    vals = {p: (repl[p] if p in repl and repl[p] is not None else allr[p]) for p in allr}
    return sum(1 for v in vals.values() if v <= 1.0), len(vals), sum(1 for v in vals.values() if v > 1.07)
print()
print("standing (ratio (2), mplcp over the best complete-partition solver; the 111 problems; problems not in the sweep keep their goal-status ratio):")
print("goal status as published: at or below 1: %d of %d, above 1.07: %d" % count({}))
print("sweep base (mplcp off, winner off): at or below 1: %d of %d, above 1.07: %d" % count({p: v[0] for p, v in res.items()}))
print("(a) fix for mplcp only: at or below 1: %d of %d, above 1.07: %d" % count({p: v[1] for p, v in res.items()}))
print("(b) fix for both: at or below 1: %d of %d, above 1.07: %d" % count({p: v[2] for p, v in res.items()}))
print("problems of the sweep in the standing:", len(res))
