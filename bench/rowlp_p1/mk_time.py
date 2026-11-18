#!/usr/bin/env python3
"""mk_time.py <goal_status_8.md> <gs8 raw dir (unpacked time_out)> <gs8 man_short.txt> <gs8 man_long.txt> <labels, comma list of branch settings, e.g. 1,3> [alts]: timing manifest (stdout).
Problems: the 54 above 0.7 at goal status 8 (GS8 median column of the 64-problem table) and the 5 controls. Solve time of mplcp from the gs8 raw records.
Short problems (< 5 s): one task per (problem, alternation), labels main,main#2,<settings>; reps so that a label takes about 2 s; `alts` alternations (default 9).
Long problems (>= 5 s): one task per (problem, alternation, pair): pairs main,<setting> for each setting and main,main#2, 2 solves each, `alts` alternations (default 7).
Line: <problem path> <reps> <alt> <labels>"""
import glob, json, re, statistics as st, sys
md, raw, ms_, ml_, sets = sys.argv[1:6]
alts = int(sys.argv[6]) if len(sys.argv) > 6 else None
sets = sets.split(",")
losers = []
for l in open(md):
    c = [x.strip() for x in l.split("|")]
    if len(c) > 12 and c[1] in list("ABCD") and re.match(r"^\d+$", c[2]) and re.match(r"^[0-9.]+$", c[5]) and float(c[5]) > 0.7:
        if c[3] not in losers:
            losers.append(c[3])
controls = ["pop_046", "rand_t12_x5_m15_s0", "rand_t14_x5_m15_s0", "rand_t16_x5_m15_s0", "sys3x2_N6"]
names = losers + [c for c in controls if c not in losers]
d = {}
for f in (ms_, ml_):
    for l in open(f):
        t = l.split()
        if t:
            d[t[0]] = t[1]
ms = {}
for f in glob.glob(raw + "/*.json"):
    r = json.load(open(f))
    if "mplcp" in r["times"]:
        ms.setdefault(r["name"], []).append(r["times"]["mplcp"])
sys.stderr.write("losers %d controls %d\n" % (len(losers), len(controls)))
for n in names:
    s = st.median(ms[n]) / 1e3
    p = "/home/hsuhsing/rpopt/gs8/src/bench/%s/%s.json" % (d[n], n)
    if s >= 5:
        for a in range(alts or 7):
            for t in sets:
                print("%s 2 %d main,%s" % (p, a, t))
            print("%s 2 %d main,main#2" % (p, a))
    else:
        reps = 1 if s > 3 else max(1, min(300, round(2.0 / s)))
        for a in range(alts or 9):
            print("%s %d %d main,main#2,%s" % (p, reps, a, ",".join(sets)))
