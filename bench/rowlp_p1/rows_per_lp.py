#!/usr/bin/env python3
"""rows_per_lp.py <gate dir> <time report md>: per problem of the gate set the mean live rows per row LP and the LPs (from the setting-1 runs), joined with the
setting-3 median time ratio of the timing report, sorted by rows per LP."""
import glob, os, re, sys
g, rep = sys.argv[1:3]
tr = {}
for l in open(rep):
    c = [x.strip() for x in l.split("|")]
    if len(c) > 8 and re.match(r"^[0-9.]+ ", c[7] or ""):
        tr[c[1]] = (c[3], c[7].split()[0])
rows = []
for e in glob.glob(g + "/hash_1/*.err"):
    n = os.path.basename(e)[:-4]
    m = re.search(r"rowlp counts \[([0-9, ]+)\]", open(e).read())
    if not m:
        continue
    v = [int(x) for x in m.group(1).split(",")]
    if v[0] == 0:
        continue
    rows.append((v[3] / v[0], v[0], n))
for r, k, n in sorted(rows):
    if n in tr:
        print("%-22s rows/LP %6.1f  LPs %9d  GS8 %s  time ratio (setting 1) %s" % (n, r, k, tr[n][0], tr[n][1]))
