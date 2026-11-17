#!/usr/bin/env python3
# kinds.py : for the problems with implied rows (det_1e-8.txt) say whether the problem file has a Q (mpQP) or not (mpLP). Run from ppopt_rs/.
import json, os
paths = {l.split()[0]: l.split()[1] for l in open('bench/dep_rows/manifest_det.txt')}
names = [l.split()[0] for l in open('bench/results/mplcp_dep_rows_raw/det_1e-8.txt') if int(l.split()[6]) > 0]
for n in names:
    base = os.path.basename(paths[n])
    loc = None
    for d in ['bench/problems_large/', 'bench/problems/', 'bench/problems_highdim/']:
        if os.path.exists(d + base):
            loc = d + base
    if loc is None:
        print(n, 'unknown')
        continue
    print(n, 'mpQP' if json.load(open(loc)).get('Q') else 'mpLP')
