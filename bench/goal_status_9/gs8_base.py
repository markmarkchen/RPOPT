#!/usr/bin/env python3
"""gs8_base.py <mplcp_goal_status_8.md> <gs7_base.csv> <gs7_groups.csv> > gs8_base.csv
The goal-status-8 standing of all 111 problems: the 80 re-timed rows from the tables of the goal-status-8 write-up
(GS8 median column, winner), the 31 carried rows from gs7_base.csv (ratio2, their goal-status-7 or goal-status-4 ratios)."""
import csv, sys
md, b7, grp = sys.argv[1:4]
rows = {}
for ln in open(md):
    c = [x.strip() for x in ln.strip().strip("|").split("|")]
    if len(c) == 13 and c[2] and not c[2].startswith("---") and c[2] != "problem":
        rows[c[2]] = dict(problem=c[2], params=c[1], ratio=c[4], winner=c[10].replace(" (see note)", ""), source="gs8", lo=c[5], hi=c[6], aa=c[7])
G = {r["problem"]: r["group"] for r in csv.DictReader(open(grp))}
CONTROLS = ["pop_046", "rand_t12_x5_m15_s0", "rand_t14_x5_m15_s0", "rand_t16_x5_m15_s0", "sys3x2_N6"]
out = []
for r in csv.DictReader(open(b7)):
    p = r["problem"]
    if p in rows:
        d = rows[p]
    else:
        d = dict(problem=p, params=r["params"], ratio=r["ratio2"], winner=r["best2"], source="carried", lo="", hi="", aa="")
    d["group"] = G.get(p) or ("control" if p in CONTROLS else ("guard" if p in rows else "carried"))
    out.append(d)
w = csv.DictWriter(sys.stdout, ["problem", "params", "ratio", "winner", "source", "group", "lo", "hi", "aa"])
w.writeheader(); w.writerows(out)
