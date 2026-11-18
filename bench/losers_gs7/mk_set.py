#!/usr/bin/env python3
"""The problems of goal status 7 with solve-only ratio (2) above 0.7: from the 63 re-timed rows of mplcp_goal_status_7.md, the rest from the
goal-status-4 table. Writes set.csv (problem, params, regions, mplcp_ms, ratio, winner, source)."""
import os, re, sys
res = sys.argv[1]
G = {}
sec = open(f"{res}/mplcp_goal_status_4.md").read().split("### All problems")[1].split("### 20 and 30 parameters")[0]
for line in sec.splitlines():
    c = [x.strip() for x in line.strip().strip("|").split("|")]
    if len(c) == 12 and c[0].isdigit():
        G[c[1]] = dict(par=int(c[0]), regions=c[2], ms=c[3], ratio=float(c[10]), winner=(c[5] if c[8] == "same" else c[8]), src="GS4")
txt = open(f"{res}/mplcp_goal_status_7.md").read()
for part in (txt.split("## Result: the 46 problems of goal status 6")[1].split("pop_045 (outside")[0],):
    for line in part.splitlines():
        c = [x.strip() for x in line.strip().strip("|").split("|")]
        if len(c) >= 8 and c[0].isdigit() and c[1] in G:
            w = c[5].split()
            G[c[1]].update(regions=c[2], ms=c[3], ratio=float(c[6]), winner=w[0], src="GS7")
out = ["problem,params,regions,mplcp_ms,ratio,winner,source"]
for p, d in sorted(G.items(), key=lambda kv: -kv[1]["ratio"]):
    if d["ratio"] > 0.7:
        out.append(f"{p},{d['par']},{d['regions']},{d['ms']},{d['ratio']},{d['winner']},{d['src']}")
open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "set.csv"), "w").write("\n".join(out) + "\n")
print(len(out) - 1)
