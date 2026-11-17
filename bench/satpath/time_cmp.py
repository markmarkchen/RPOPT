#!/usr/bin/env python3
"""time_cmp.py <out/time_dir> [base_label=0] [aa_label=0#2]: per problem the median over alternations of t(label)/t(base) for every other label, with the A/A pair
next to it, then the median over problems (geometric mean too). Also the instruction totals of out/cg_<suffix> when given as the second argument dir."""
import glob, json, math, os, statistics, sys, collections
d = sys.argv[1]
base = sys.argv[2] if len(sys.argv) > 2 else "0"
by = collections.defaultdict(list)
for f in glob.glob(d + "/*.json"):
    r = json.load(open(f))
    by[r["name"]].append(r)
labels = None
rows = []
for name, recs in sorted(by.items()):
    ratios = collections.defaultdict(list)
    for r in recs:
        t = r["times"]
        if base not in t:
            continue
        for k, v in t.items():
            if k != base:
                ratios[k].append(v / t[base])
    rows.append((name, len(recs), {k: statistics.median(v) for k, v in ratios.items()}, {k: (min(v), max(v)) for k, v in ratios.items()}))
labs = sorted({k for r in rows for k in r[2]})
print("problem alts " + " ".join("%s/%s(min-max)" % (k, base) for k in labs))
for name, n, med, rng in rows:
    print(name, n, " ".join("%.3f(%.2f-%.2f)" % (med[k], rng[k][0], rng[k][1]) if k in med else "-" for k in labs))
for k in labs:
    v = [r[2][k] for r in rows if k in r[2]]
    print("MEDIAN over %d problems of %s/%s: %.3f  geomean %.3f  min %.3f max %.3f" % (len(v), k, base, statistics.median(v), math.exp(sum(math.log(x) for x in v) / len(v)), min(v), max(v)))
