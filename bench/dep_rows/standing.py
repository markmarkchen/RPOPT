#!/usr/bin/env python3
# standing.py <timing dir>: per problem and variant the median absolute time of each solver over all tasks that ran it, and mplcp over the best other solver.
import glob, json, statistics, sys
from collections import defaultdict

t = defaultdict(list)
reg = {}
for f in glob.glob(sys.argv[1] + "/*.json"):
    r = json.load(open(f))
    for e, v in r["res"].items():
        if v["ms"]:
            t[(r["problem"], e.split("#")[0])].append(v["ms"])
            reg[(r["problem"], e.split("#")[0])] = v["regions"]
names = {"m": "mplcp", "g": "graph", "c": "combinatorial", "d": "parametric_daqp"}
print("| problem | variant | mplcp (fix off) ms | mplcp (fix on) ms | graph ms | graph (fix on) ms | combinatorial ms | parametric_daqp ms | mplcp / best other with at least 95% of mplcp regions (fix off) |")
print("|---|---|--:|--:|--:|--:|--:|--:|--:|")
for p in ["pop_014", "pop_009", "pop_021", "rand_t8_x5_m20_s1", "masses4_N3"]:
    for v in ["base", "combo1"]:
        def med(a, d=0):
            x = t.get((p, f"{a}:{d}:{v}"))
            return statistics.median(x) if x else None
        m, m1, g, g1, c, d = med("m"), med("m", 1), med("g"), med("g", 1), med("c"), med("d")
        mreg = reg.get((p, f"m:0:{v}"), 0)
        others = [x for a, x in (("g", g), ("c", c), ("d", d)) if x and reg.get((p, f"{a}:0:{v}"), 0) >= 0.95 * mreg]
        best = min(others) if others else None
        f = lambda x: f"{x:.2f}" if x is not None else ""
        print(f"| {p} | {v} | {f(m)} | {f(m1)} | {f(g)} | {f(g1)} | {f(c)} | {f(d)} | {f(m / best) if m and best else ''} |")
