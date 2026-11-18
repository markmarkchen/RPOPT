#!/usr/bin/env python3
"""mk_time.py <gate_base.txt> <dir of main hash outputs (out/gate/hash_main of the chain-skip or this run)> [alternations]: timing manifest (stdout).
Problems: the five losers and the controls pop_017, pop_097, masses4_N3, rand_t8_x5_m20_s1. One task per (problem, alternation), labels main,main#2,br
(main#2 is the A/A partner), reps so that a label takes about 1.5 s (1 to 1000). Line: <problem path> <reps> <alt> <labels>"""
import re, sys
base = [l.split() for l in open(sys.argv[1]) if l.strip() and l.split()[0] == "hash"]
path = {f[2]: f[3] for f in base}
gd = sys.argv[2]
alts = int(sys.argv[3]) if len(sys.argv) > 3 else 11
names = ["pop_014","pop_059","pop_009","pop_083","pop_012","pop_075","pop_008","pop_043","masses2_N4","pop_017","rand_t8_x5_m20_s1"]
for n in names:
    s = max(float(re.search(r"solve_s ([0-9.]+)", open("%s/%s.out" % (gd, n)).read()).group(1)), 1e-4)
    reps = max(1, min(1000, round(1.5 / s)))
    for a in range(alts):
        print("%s %d %d main,main#2,br" % (path[n], reps, a))
