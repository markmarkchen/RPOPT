#!/usr/bin/env python3
"""time_cmp.py <raw time dir>: per problem the median ratio br/main and main#2/main (the A/A), with min..max, over the tasks that ran both,
as a markdown table, then the median over the nine clip problems and over the controls."""
import glob, json, sys, statistics as st, collections
d = sys.argv[1]
cols = [("main#2", "A/A"), ("br", "clip-fast / main")]
LOSERS = ["pop_014", "pop_059", "pop_009", "pop_083", "pop_012", "pop_075", "pop_008", "pop_043", "masses2_N4"]
rat = collections.defaultdict(list)
for f in sorted(glob.glob(d + "/*.json")):
    r = json.load(open(f))
    t = r["times"]
    for lab, tag in cols:
        if "main" in t and lab in t:
            rat[(r["name"], tag)].append(t[lab] / t["main"])
names = [n for n in LOSERS if (n, "A/A") in rat] + sorted({n for n, _ in rat} - set(LOSERS))
print("| problem | n | " + " | ".join(c[1] for c in cols) + " |")
print("|---|---|" + "---|" * len(cols))
med = collections.defaultdict(list)
for n in names:
    cells = []
    for _, tag in cols:
        v = rat.get((n, tag))
        cells.append("%.3f (%.3f..%.3f)" % (st.median(v), min(v), max(v)) if v else "-")
        if v:
            med[(n in LOSERS, tag)].append(st.median(v))
    print("| %s | %d | %s |" % (n, max(len(rat.get((n, tag), [])) for _, tag in cols), " | ".join(cells)))
print()
for grp, lab in ((True, "nine clip problems"), (False, "controls")):
    print("median over %s: " % lab + ", ".join("%s %.3f (%d problems)" % (tag, st.median(med[(grp, tag)]), len(med[(grp, tag)])) for _, tag in cols if med[(grp, tag)]))
