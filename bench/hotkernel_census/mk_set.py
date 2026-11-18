#!/usr/bin/env python3
"""Reads the 54 losers of goal status 8 (status 'above 0.7' or 'within noise of 0.7') from results/mplcp_goal_status_8.md, joins mplcp_ms from
losers_gs7/set.csv, writes set.csv (problem,group,params,gs8,winner,mplcp_ms,regions,n,run) and man_cg.txt ("problem n" per line, run ones only).
Run if mplcp_ms <= LIMIT; n solves = clamp(BUDGET/ms, 1, 20)."""
import csv, os
d = os.path.dirname(os.path.abspath(__file__)); b = os.path.dirname(d)
LIMIT, BUDGET = 6000.0, 1000.0
g8 = {}
for l in open(f"{b}/results/mplcp_goal_status_8.md"):
    if l.startswith("| ") and l.count("|") > 10 and ("above 0.7" in l or "within noise" in l):
        c = [x.strip() for x in l.split("|")]
        g8[c[3]] = dict(group=c[1], params=c[2], gs8=c[5], winner=c[11].split(" (")[0])
rows = {r["problem"]: r for r in csv.DictReader(open(f"{b}/losers_gs7/set.csv"))}
out, man = [], []
for p, v in g8.items():
    r = rows[p]; ms = float(r["mplcp_ms"])
    run = ms <= LIMIT; n = max(1, min(20, int(BUDGET / ms)))
    out.append(dict(problem=p, **v, mplcp_ms=ms, regions=r["regions"], n=n if run else 0, run=int(run)))
    if run: man.append(f"{p} {n}")
out.sort(key=lambda r: r["mplcp_ms"])
w = csv.DictWriter(open(f"{d}/set.csv", "w"), fieldnames=list(out[0])); w.writeheader(); w.writerows(out)
open(f"{d}/man_cg.txt", "w").write("\n".join(man) + "\n")
print(len(out), "losers;", len(man), "run;", [r["problem"] for r in out if not r["run"]])
for r in out: print(r["problem"], r["group"], r["mplcp_ms"], r["n"], r["winner"])
