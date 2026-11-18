#!/usr/bin/env python3
"""Ranges of the mplcp-only cost groups over the problems with callgrind. Usage: lever_stats.py <all_problems.json>"""
import collections, json, statistics as st, sys

d = json.load(open(sys.argv[1]))


def sh(x, g):
    m = x["cg"]["mplcp"]
    return 100 * m["lev"].get(g, {}).get("Ir", 0) / m["tot"]["Ir"]


def ar(x, a):
    m = x["cg"]["mplcp"]
    return 100 * m["areas"].get(a, {}).get("Ir", 0) / m["tot"]["Ir"]


cg = {p: x for p, x in d.items() if "cg" in x}
print("problems with callgrind:", len(cg))
for g in ["clip", "boxchain", "adjacent", "rank1+pivot", "build_region"]:
    v = [(sh(x, g), p) for p, x in cg.items()]
    nz = [a for a, p in v if a >= 3]
    print(g, "n>=3%:", len(nz), "min", round(min(nz), 1), "max", [round(v_[0], 1) for v_ in [max(v)]], max(v)[1], "median", round(st.median(nz), 1))
v = [(ar(x, "alloc"), p) for p, x in cg.items()]
print("alloc area", round(min(v)[0], 1), max(v), round(st.median(a for a, p in v), 1))
v = [(ar(x, "lp"), p) for p, x in cg.items()]
print("lp area", round(min(v)[0], 1), max(v), round(st.median(a for a, p in v), 1), "n>=25:", sum(1 for a, p in v if a >= 25))
ns = [(sh(x, "adjacent") + sh(x, "rank1+pivot"), p) for p, x in cg.items()]
print("neighbour stack", round(min(ns)[0], 1), max(ns), round(st.median(a for a, p in ns), 1))
bx = [p for p, x in cg.items() if sh(x, "boxchain") >= 10]
print("box chain >= 10%:", len(bx), round(min(sh(cg[p], "boxchain") for p in bx), 1), round(max(sh(cg[p], "boxchain") for p in bx), 1))
for p, x in cg.items():
    if sh(x, "clip") < 30 and sh(x, "boxchain") < 10:
        print("C", p, x["params"], "lp", round(ar(x, "lp"), 1), "build_region", round(sh(x, "build_region"), 1))
G = collections.defaultdict(list)
for p, x in d.items():
    G["<=5" if x["params"] <= 5 else ">=6"].append(x["hw"]["r_ipc"])
print({k: (len(v), round(st.median(v), 3)) for k, v in G.items()})
