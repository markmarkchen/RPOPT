#!/usr/bin/env python3
"""gate_cmp.py <out/gate>: sorted sets of the main run against each other label, per kind; lists differing problems and the region_hash/solve_s lines."""
import glob, os, re, sys
d = sys.argv[1]
def sh(out):
    m = re.search(r"region_hash\s+(\S+)", open(out).read())
    return m.group(1) if m else None
for kind in ("hash", "ws"):
    base = {os.path.basename(f)[:-4]: f for f in glob.glob(f"{d}/{kind}_main/*.out")}
    labs = sorted(os.path.basename(x)[len(kind) + 1:] for x in glob.glob(f"{d}/{kind}_*") if not x.endswith("_main"))
    for lab in labs:
        same, bad, miss, hdiff = 0, [], [], []
        for n, f in sorted(base.items()):
            g = f"{d}/{kind}_{lab}/{n}.out"
            if not os.path.exists(g):
                miss.append(n)
                continue
            if open(f[:-4] + ".sets").read() == open(g[:-4] + ".sets").read():
                same += 1
                if kind == "hash" and sh(f) != sh(g):
                    hdiff.append(n)
            else:
                bad.append(n)
        print(f"{kind} bits {lab}: {len(base)} main tasks, sets identical {same}, differ {bad}, missing {len(miss)} {miss[:8]}, identical sets but region_hash differs {hdiff}")
