#!/usr/bin/env python3
# usage: mkman.py <det manifest> > manifest.txt
# The 163 programs of the dep_rows det manifest (157 benchmark + 6 of 20/30 parameters; the walk-fix copies and repeated names dropped) as base,
# then the 40 non-base walk variants of 5 problems (the base is among the 163, budget1 is the base data).
import sys
H = "/home/hsuhsing/rpopt/presolve-census"
seen = set()
for l in open(sys.argv[1]):
    n, p = l.split()[:2]
    if "walk-fix" in p or n in seen:
        continue
    seen.add(n)
    if "/dd/hd/" in p:
        p = f"{H}/hd/{p.split('/')[-1]}"
    print(n, p, "base")
for n in ["masses3_N6", "masses4_N3", "masses5_N3", "pop_005", "rand_t12_x5_m15_s0"]:
    for v in ["row:0.1:1e6", "row:0.1:1e-6", "row:0.4:1e6", "row:0.4:1e-6", "row:0.7:1e6", "row:0.7:1e-6", "theta:1e3", "theta:1e-3"]:
        print(n, f"{H}/walk/{n}.json", v)
