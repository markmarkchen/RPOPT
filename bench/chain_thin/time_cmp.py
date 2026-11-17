#!/usr/bin/env python3
"""time_cmp.py <raw time dir> <bits>: per-problem median ratio branch/main and the A/A ratio (main#2/main), with min and max over tasks."""
import glob, json, sys, statistics as st, collections
d, bits = sys.argv[1], sys.argv[2]
ab, aa, reg = collections.defaultdict(list), collections.defaultdict(list), {}
for f in sorted(glob.glob(f"{d}/*.json")):
    r = json.load(open(f))
    t = r["times"]
    if "main" in t and bits in t:
        ab[r["name"]].append(t[bits] / t["main"])
        reg[r["name"]] = (r["regions"]["main"], r["regions"][bits])
    if "main" in t and "main#2" in t:
        aa[r["name"]].append(t["main#2"] / t["main"])
def s(v):
    return f"{st.median(v):.3f} ({min(v):.3f}..{max(v):.3f}, n={len(v)})"
print("| problem | A/B median (min..max) | A/A median (min..max) | regions main / branch |")
print("|---|---|---|---|")
for n in sorted(ab):
    print(f"| {n} | {s(ab[n])} | {s(aa[n])} | {reg[n][0]} / {reg[n][1]} |")
