#!/usr/bin/env python3
"""mk_manifest.py <bench dir> <results dir>: writes man_short.txt and man_long.txt of goal status 7 into the current directory.
The 47 problems of goal status 6 keep their task lines (same competitors, same repetitions); the problems the three changes
touched that are not in that set (chain-skip fire table at T = 3.667, masses problems of the chain-thin timing) are added with
the goal-status-4 best other solvers (1) and (2), plus parametric_daqp, graph and combinatorial_graph where the goal-status-4
ratio is above 0.85 (so that a closer reference is not missed). Line format: name dir reps alt labels."""
import os, sys
bench, resd = sys.argv[1:3]
NEW = ["pop_005", "pop_011", "pop_030", "pop_046", "pop_047", "pop_076", "pop_084", "pop_091", "rand_t10_x5_m15_s0", "rand_t10_x6_m18_s0",
       "rand_t12_x5_m15_s0", "rand_t12_x5_m20_s0", "rand_t14_x5_m15_s0", "rand_t16_x5_m15_s0", "rand_t8_x5_m15_s0", "masses3_N4", "masses5_N2"]
G4 = {}
sec = open(resd + "/mplcp_goal_status_4.md").read().split("### All problems")[1].split("### 20 and 30 parameters")[0]
for line in sec.splitlines():
    c = [x.strip() for x in line.strip().strip("|").split("|")]
    if len(c) == 12 and c[0].isdigit():
        G4[c[1]] = dict(ms=float(c[3]), b1=c[5], r1=float(c[7]), b2=(c[5] if c[8] == "same" else c[8]), r2=float(c[10]))
short = open(bench + "/goal_status_6/man_short.txt").read().splitlines()
long_ = open(bench + "/goal_status_6/man_long.txt").read().splitlines()
# the goal-status-6 pair lines of a long problem: (mplcp, mplcp#2) and (mplcp, X) for each competitor, 3 alternations
def where(p):
    for d in ("problems", "problems_large", "problems_highdim"):
        if os.path.exists(f"{bench}/{d}/{p}.json"):
            return d
    raise SystemExit("no problem file " + p)
S, L = list(short), list(long_)
for p in NEW:
    g = G4[p]
    comp = [g["b1"]] + ([g["b2"]] if g["b2"] != g["b1"] else [])
    if g["r2"] > 0.85 or p.startswith("masses"):
        for x in ("parametric_daqp", "graph", "combinatorial_graph") if not p.startswith("masses") else ("combinatorial", "graph"):
            if x not in comp:
                comp.append(x)
    d = where(p)
    if g["ms"] > 5000:
        for alt in range(3):
            for lab in ["mplcp#2"] + comp:
                L.append(f"{p} {d} 2 {alt} mplcp,{lab}")
    else:
        reps = 3 if g["ms"] >= 1000 else (7 if g["ms"] >= 4 else (51 if g["ms"] >= 0.2 else 301))
        nalt = 4 if 1000 <= g["ms"] <= 5000 else 5
        for alt in range(nalt):
            S.append(f"{p} {d} {reps} {alt} mplcp,mplcp#2," + ",".join(comp))
open("man_short.txt", "w").write("\n".join(S) + "\n")
open("man_long.txt", "w").write("\n".join(L) + "\n")
print(len(S), len(L))
for p in NEW:
    print(p, G4[p])
