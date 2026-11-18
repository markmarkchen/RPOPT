#!/usr/bin/env python3
"""mk_time.py <gate_base.txt> <out/gate/hash_main> [alternations]: timing manifest (stdout): pop_021, pop_010 and group-B problems with 6 to 16 parameters.
One task per (problem, alternation), labels main,main#2,br (main#2 is the A/A partner); reps so that a label takes about 1.5 s (2 for pop_097, about 5 s)."""
import re, sys
base = [l.split() for l in open(sys.argv[1]) if l.strip() and l.split()[0] == "hash"]
path = {f[2]: f[3] for f in base}
gd = sys.argv[2]
alts = int(sys.argv[3]) if len(sys.argv) > 3 else 9
names = ["pop_021", "pop_010", "pop_086", "pop_017", "pop_090", "pop_097", "rand_t6_x5_m20_s1", "rand_t8_x5_m20_s0", "rand_t8_x5_m20_s1",
         "rand_t10_x5_m20_s0", "rand_t12_x5_m20_s0", "rand_t16_x5_m15_s0", "masses4_N3"]
for n in names:
    s = max(float(re.search(r"solve_s ([0-9.]+)", open("%s/%s.out" % (gd, n)).read()).group(1)), 1e-4)
    reps = 2 if n == "pop_097" else max(1, min(1000, round(1.5 / s)))
    for a in range(alts):
        print("%s %d %d main,main#2,br" % (path[n], reps, a))
