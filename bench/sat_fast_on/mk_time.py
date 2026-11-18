#!/usr/bin/env python3
"""mk_time.py <gate_base.txt> <gs7_groups.csv> <dir of main hash outputs (out/gate/hash_main)> [alternations] [long_s]: timing manifest (stdout).
Problems: the five former losers (pop_059 pop_014 pop_009 pop_021 pop_010), every group A and group C problem of gs7_groups.csv, 8 group B problems
(every 4th by cycles ratio, from the third). Optional arguments 6 and 7: first alternation number and a comma list of problems, to add alternations. A problem whose main solve_s (gate profile) is at most long_s (default 5) gets one task per (problem, alternation)
with labels main,main#2,br and reps so that a label takes about 1.5 s (1 to 1000); a longer one gets two tasks per alternation, labels main,br and
main,main#2 (the A/A pair), 2 solves each. Line: <problem path> <reps> <alt> <labels>"""
import csv, re, sys
base = [l.split() for l in open(sys.argv[1]) if l.strip() and l.split()[0] == "hash"]
path = {f[2]: f[3] for f in base}
rows = list(csv.DictReader(open(sys.argv[2])))
gd = sys.argv[3]
alts = int(sys.argv[4]) if len(sys.argv) > 4 else 11
long_s = float(sys.argv[5]) if len(sys.argv) > 5 else 5.0
first = int(sys.argv[6]) if len(sys.argv) > 6 else 0          # first alternation number (a second call adds alternations to the same problems)
only = sys.argv[7].split(",") if len(sys.argv) > 7 else None   # restrict to these problems
losers = ["pop_059", "pop_014", "pop_009", "pop_021", "pop_010"]
a = [r["problem"] for r in rows if r["group"] == "A"]
c = [r["problem"] for r in rows if r["group"] == "C"]
b = [r["problem"] for r in sorted((r for r in rows if r["group"] == "B"), key=lambda r: float(r["cycles"]))]
bsel = b[2::4][:8]
names = []
for n in losers + a + c + bsel:
    if n not in names:
        names.append(n)
sys.stderr.write("problems %d: losers %s | A %s | C %s | B %s\n" % (len(names), losers, a, c, bsel))
for n in names:
    if only and n not in only:
        continue
    s = max(float(re.search(r"solve_s ([0-9.]+)", open("%s/%s.out" % (gd, n)).read()).group(1)), 1e-4)
    if s <= long_s:
        reps = max(1, min(1000, round(1.5 / s)))
        for k in range(first, first + alts):
            print("%s %d %d main,main#2,br" % (path[n], reps, k))
    else:
        for k in range(first, first + alts):
            print("%s 2 %d main,br" % (path[n], k))
            print("%s 2 %d main,main#2" % (path[n], k))
