#!/usr/bin/env python3
"""census_cmp.py <census dir>: per problem, the lp_census counters (regions, calls, infeasible, counters, pg) of the reruns of main (labels main, main2,
main3, ...) and of br. An index is noise (a clock reading) when the main runs disagree; br must equal main on all the others."""
import glob, json, os, collections, sys
d = sys.argv[1]
by = collections.defaultdict(dict)
for f in glob.glob(d + "/*.json"):
    n, lab = os.path.basename(f)[:-5].rsplit(".", 1)
    by[n][lab] = json.load(open(f))


def flat(v):
    if not isinstance(v, list):
        return [v]
    return [z for e in v for z in flat(e)]


bad = 0
for n, r in sorted(by.items()):
    mains = [k for k in r if k.startswith("main")]
    if "br" not in r or len(mains) < 2:
        print(n, "incomplete", sorted(r))
        bad += 1
        continue
    tot = diff = 0
    for key in ("regions", "calls", "infeasible", "counters", "pg"):
        runs = [flat(r[m][key]) for m in mains]
        b = flat(r["br"][key])
        for i, vals in enumerate(zip(*runs)):
            if len(set(vals)) == 1:
                tot += 1
                if vals[0] != b[i]:
                    diff += 1
                    print("  DIFF", n, key, i, vals[0], b[i])
    print(n, "main runs", len(mains), "regions", r["main"]["regions"], r["br"]["regions"], "stable counters", tot, "differing", diff)
    bad += diff
print("TOTAL differing", bad)
