#!/usr/bin/env python3
"""mk_manifest.py <bench dir> <results dir> <gs7_base.csv> <gs7 time_out>: writes man_short.txt and man_long.txt of goal status 8.
Target set: every problem with goal-status-7 ratio (2) above 0.7 (64), every problem from 0.65 to 0.7 (11, guard band), and 5 controls
well below 0.7. Competitors: for a problem timed in goal status 7, the labels it had there; for a carried one (goal-status-4 ratio),
the goal-status-4 best other solvers (1) and (2), plus parametric_daqp, graph and combinatorial_graph when the ratio is above 0.85
(masses: combinatorial, graph). Repetitions and alternations as goal status 7 (by mplcp ms); long problems (mplcp ms above 5000, or
a competitor that slow) get one pair task per (alternation, competitor), 2 timed solves, 3 alternations. Line: name dir reps alt labels."""
import csv, glob, json, os, sys
bench, resd, base, t7 = sys.argv[1:5]
rows = list(csv.DictReader(open(base)))
sel = [r for r in rows if float(r["ratio2"]) > 0.7 or 0.65 <= float(r["ratio2"]) <= 0.7]
CONTROLS = ["pop_046", "rand_t12_x5_m15_s0", "rand_t14_x5_m15_s0", "rand_t16_x5_m15_s0", "sys3x2_N6"]
by = {r["problem"]: r for r in rows}
sel += [by[c] for c in CONTROLS]
G4 = {}
sec = open(resd + "/mplcp_goal_status_4.md").read().split("### All problems")[1].split("### 20 and 30 parameters")[0]
for line in sec.splitlines():
    c = [x.strip() for x in line.strip().strip("|").split("|")]
    if len(c) == 12 and c[0].isdigit():
        G4[c[1]] = dict(ms=float(c[3]), b1=c[5], r1=float(c[7]), b2=(c[5] if c[8] == "same" else c[8]), r2=float(c[10]))
labs = {}
for f in glob.glob(t7 + "/*.json"):
    r = json.load(open(f))
    labs.setdefault(r["name"], set()).update(k for k in r["times"] if k not in ("mplcp", "mplcp#2"))
def where(p):
    for d in ("problems", "problems_large", "problems_highdim"):
        if os.path.exists(f"{bench}/{d}/{p}.json"):
            return d
    return "ab_prob"  # time_task.py falls back to ~/rpopt/mplcp-build-speed/ab_prob/<name>.json
S, L, info = [], [], []
for r in sel:
    p = r["problem"]; g = G4[p]
    if p in labs:
        comp = sorted(labs[p]); ms = float(r["ms"])
    else:
        comp = [g["b1"]] + ([g["b2"]] if g["b2"] != g["b1"] else []); ms = g["ms"]
        if g["r2"] > 0.85 or p.startswith("masses"):
            for x in (("parametric_daqp", "graph", "combinatorial_graph") if not p.startswith("masses") else ("combinatorial", "graph")):
                if x not in comp:
                    comp.append(x)
    d = where(p)
    info.append((p, d, ms, ",".join(comp)))
    if ms > 5000:
        for alt in range(3):
            for lab in ["mplcp#2"] + comp:
                L.append(f"{p} {d} 2 {alt} mplcp,{lab}")
    else:
        reps = 3 if ms >= 1000 else (7 if ms >= 4 else (51 if ms >= 0.2 else 301))
        nalt = 4 if 1000 <= ms <= 5000 else 5
        for alt in range(nalt):
            S.append(f"{p} {d} {reps} {alt} mplcp,mplcp#2," + ",".join(comp))
open("man_short.txt", "w").write("\n".join(S) + "\n")
open("man_long.txt", "w").write("\n".join(L) + "\n")
print(len(sel), "problems;", len(S), "short tasks;", len(L), "long tasks")
for i in info:
    print(*i)
