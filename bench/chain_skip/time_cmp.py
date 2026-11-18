#!/usr/bin/env python3
"""time_cmp.py <raw time dir> [fire.md]: per problem the median ratio (branch with T over main; main#2 over main is the A/A) over the tasks that ran both,
as a markdown table, then the median over problems of each column (the A/A column gives the noise floor)."""
import glob, json, sys, statistics as st, collections
d = sys.argv[1]
cols = [("main#2", "A/A"), ("3.667", "T=3.667"), ("4.5", "T=4.5"), ("6", "T=6")]
rat = collections.defaultdict(list)
for f in sorted(glob.glob(d + "/*.json")):
    r = json.load(open(f))
    t = r["times"]
    for lab, tag in cols:
        if "main" in t and lab in t:
            rat[(r["name"], tag)].append(t[lab] / t["main"])
names = sorted({n for n, _ in rat})
print("| problem | n | " + " | ".join(c[1] for c in cols) + " |")
print("|---|---|" + "---|" * len(cols))
med = collections.defaultdict(list)
for n in names:
    cells = []
    for _, tag in cols:
        v = rat.get((n, tag))
        if v:
            cells.append("%.3f (%.3f..%.3f)" % (st.median(v), min(v), max(v)))
            med[tag].append(st.median(v))
        else:
            cells.append("-")
    k = max(len(rat.get((n, tag), [])) for _, tag in cols)
    print("| %s | %d | %s |" % (n, k, " | ".join(cells)))
print()
print("median over problems: " + ", ".join("%s %.3f (%d problems)" % (tag, st.median(med[tag]), len(med[tag])) for _, tag in cols if med[tag]))
