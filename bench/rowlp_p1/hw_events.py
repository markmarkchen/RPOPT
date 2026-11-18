#!/usr/bin/env python3
"""hw_events.py <hw dir> <problem>...: per problem and label the per-solve instructions, cycles, branch misses and L1d misses (hw_profile groups A and B), as ratios to main."""
import json, os, sys
d = sys.argv[1]
print("| problem | label | instr | cycles | branch misses | L1d misses | median ms |")
print("|---|---|---:|---:|---:|---:|---:|")
for n in sys.argv[2:]:
    r = {}
    for l in ("main", "1", "3"):
        f = f"{d}/{n}.{l}.json"
        if os.path.exists(f):
            x = json.load(open(f))
            k = x["reps"]
            r[l] = (x["A"]["instructions"] / k, x["A"]["cycles"] / k, x["A"]["branch_misses"] / k, x["B"]["l1d_misses"] / k, x["A"]["median_ms"])
    for l in ("main", "1", "3"):
        if l in r and "main" in r:
            print("| %s | %s | %s | %s | %s | %s | %.2f |" % (n, l, *("%.3f" % (r[l][i] / r["main"][i]) for i in range(4)), r[l][4]))
