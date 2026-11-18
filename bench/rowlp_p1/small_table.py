#!/usr/bin/env python3
"""small_table.py <lpc dir> <hw dir>: LP-census row-LP counts (redundancy purpose, LP kind) and retired instructions per solve (hw_profile, mean of the three
groups divided by reps), per problem for main, ROWLP=0, 1, 3, as markdown."""
import glob, json, os, statistics as st, sys
lpc, hw = sys.argv[1:3]
labs = ["main", "0", "1", "3"]
print("| problem | regions (main / 1 / 3) | " + " | ".join(f"row LPs {l}" for l in labs) + " |")
print("|---|---|" + "---:|" * len(labs))
names = sorted({os.path.basename(f).rsplit(".", 2)[0] for f in glob.glob(lpc + "/*.json")})
for n in names:
    c = {l: json.load(open(f"{lpc}/{n}.{l}.json")) for l in labs if os.path.exists(f"{lpc}/{n}.{l}.json")}
    print("| %s | %s | %s |" % (n, " / ".join(str(c[l]["regions"]) for l in ("main", "1", "3") if l in c), " | ".join(str(c[l]["calls"][0][0]) if l in c else "-" for l in labs)))
print()
print("| problem | instructions per solve main (G) | ROWLP=0 / main | ROWLP=1 / main | ROWLP=3 / main | median ms main | 1 | 3 | nodes |")
print("|---|---:|---:|---:|---:|---:|---:|---:|---|")
names = sorted({os.path.basename(f).rsplit(".", 2)[0] for f in glob.glob(hw + "/*.json")})
for n in names:
    ins, ms, nd = {}, {}, set()
    for l in labs:
        f = f"{hw}/{n}.{l}.json"
        if not os.path.exists(f):
            continue
        r = json.load(open(f))
        reps = r["reps"]
        ins[l] = st.mean(r[g]["instructions"] for g in "ABC") / reps
        ms[l] = st.median(r[g]["median_ms"] for g in "ABC")
        if os.path.exists(f + ".node"):
            nd.add(open(f + ".node").read().split()[1])
    print("| %s | %.3f | %s | %s | %s | %.1f | %.1f | %.1f | %s |" % (n, ins["main"] / 1e9, *("%.4f" % (ins[l] / ins["main"]) for l in ("0", "1", "3")), ms["main"], ms["1"], ms["3"], ",".join(sorted(nd))))
