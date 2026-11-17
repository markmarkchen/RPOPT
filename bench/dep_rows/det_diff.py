#!/usr/bin/env python3
# det_diff.py <old det file> <new det file>: problems whose removed count changed or that have undecided / uncertified rows (new format with undecided at field 12)
import sys
old = {l.split()[0]: l.split() for l in open(sys.argv[1])}
new = {l.split()[0]: l.split() for l in open(sys.argv[2])}
print("missing in new:", [n for n in old if n not in new])
tot_u = tot_c = 0
for n in sorted(new):
    r = new[n]
    u, c = int(r[12]), int(r[14])
    tot_u += u
    tot_c += c
    o = old.get(n)
    if o and (o[6] != r[6] or u or c):
        print(n, "removed old", o[6], "new", r[6], "undecided", u, "uncertified", c, "maxbound", r[16])
print("problems", len(new), "removed", sum(int(r[6]) for r in new.values()), "with removal", sum(1 for r in new.values() if int(r[6]) > 0), "undecided", tot_u, "uncertified", tot_c)
