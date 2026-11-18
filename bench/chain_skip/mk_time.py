#!/usr/bin/env python3
"""mk_time.py <fire.md> <man_counts.txt> <gate dir>: timing manifest (stdout). Problems: every nt >= 6 problem where the rule fires at T = 6 (the largest T of the sweep;
it fires at least as often for every smaller T), plus the controls pop_097 and masses4_N3. Solve time from the main gate run (solve_s).
Short problems (< 5 s): one task per (problem, alternation), labels main,main#2,3.667,4.5,6, reps so that a label takes about 2 s, 9 alternations.
Long problems (>= 5 s): one task per (problem, alternation, pair): pairs main,<T> for each T and main,main#2, 2 solves each, 5 alternations.
Line: <problem path> <reps> <alt> <labels>"""
import os, re, sys
fire, man, gd = sys.argv[1:4]
path = {os.path.basename(l.split()[0])[:-5]: l.split()[0] for l in open(man) if l.strip()}
names = []
for l in open(fire):
    c = [x.strip() for x in l.split("|")]
    if len(c) > 8 and c[1] in path:
        t6 = int(c[8].split()[0])
        if t6 > 0:
            names.append(c[1])
for ctl in ("pop_097", "masses4_N3"):
    if ctl not in names:
        names.append(ctl)
TS = ["3.667", "4.5", "6"]
for n in names:
    s = max(float(re.search(r"solve_s ([0-9.]+)", open("%s/hash_main/%s.out" % (gd, n)).read()).group(1)), 1e-4)
    if s >= 5:
        for a in range(5):
            for t in TS:
                print("%s 2 %d main,%s" % (path[n], a, t))
            print("%s 2 %d main,main#2" % (path[n], a))
    else:
        reps = 1 if s > 3 else max(1, min(300, round(2.0 / s)))
        for a in range(9):
            print("%s %d %d main,main#2,%s" % (path[n], reps, a, ",".join(TS)))
