#!/usr/bin/env python3
"""Per-problem median of the paired ratio variant / baseline over the alternations, plus the A/A copy of the baseline.
usage: an_time.py <dir of r1c_pair json files> <baseline label, e.g. m0> <variants, e.g. m15,m1>"""
import json, glob, math, statistics as st, sys

d, base, variants = sys.argv[1], sys.argv[2], sys.argv[3].split(",")
by = {}
for f in glob.glob(d + "/*.json"):
    r = json.load(open(f))["res"]
    by.setdefault(r["problem"], []).append(r)
print("%-22s %4s %8s " % ("problem", "n", "base_ms") + " ".join("%8s" % v for v in variants) + "    A/A  regions equal")
allr = {v: [] for v in variants}
aa = []
for n in sorted(by):
    rs = by[n]
    out = []
    for v in variants:
        out.append(st.median([r[v]["ms"] / r[base]["ms"] for r in rs]))
        allr[v].append(out[-1])
    aa.append(st.median([r[base + "_aa"]["ms"] / r[base]["ms"] for r in rs]))
    ok = all(len({r[k]["regions"] for k in r if isinstance(r[k], dict)}) == 1 for r in rs)
    print("%-22s %4d %8.2f " % (n, len(rs), st.median([r[base]["ms"] for r in rs])) + " ".join("%8.3f" % x for x in out) + "  %5.3f  %s" % (aa[-1], ok))
gm = lambda x: math.exp(sum(math.log(v) for v in x) / len(x))
for v in variants:
    print(v, "median", round(st.median(allr[v]), 4), "geomean", round(gm(allr[v]), 4), "min", round(min(allr[v]), 3), "max", round(max(allr[v]), 3))
print("A/A median", round(st.median(aa), 4), "min", round(min(aa), 3), "max", round(max(aa), 3))

# the 6 non-losers of the ledger against the 26 losers
NON = {"pop_049", "pop_053", "pop_056", "rand_t6_x5_m20_s0", "rand_t10_x6_m18_s0", "masses5_N2"}
for v in variants:
    for label, sel in (("losers", [n for n in sorted(by) if n not in NON]), ("non-losers", [n for n in sorted(by) if n in NON])):
        if sel:
            xs = [st.median([r[v]["ms"] / r[base]["ms"] for r in by[n]]) for n in sel]
            print(v, label, len(xs), "median", round(st.median(xs), 4), "geomean", round(gm(xs), 4))
