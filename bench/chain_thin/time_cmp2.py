#!/usr/bin/env python3
"""time_cmp2.py <raw time dir>: per problem, the median (min..max) of the ratio of label b to label a over the tasks that ran both, for the pairs
main->main#2 (A/A), main->2, main->3, 2->3."""
import glob, json, sys, statistics as st, collections
d = sys.argv[1]
rat = collections.defaultdict(list)
pairs = [("main", "main#2", "A/A"), ("main", "2", "2/main"), ("main", "3", "3/main"), ("2", "3", "3/2")]
for f in sorted(glob.glob(f"{d}/*.json")):
    r = json.load(open(f))
    t = r["times"]
    for a, b, tag in pairs:
        if a in t and b in t:
            rat[(r["name"], tag)].append(t[b] / t[a])
names = sorted({n for n, _ in rat})
print("| problem | A/A (main#2/main) | 2/main | 3/main | 3/2 |")
print("|---|---|---|---|---|")
for n in names:
    cells = []
    for _, _, tag in pairs:
        v = rat.get((n, tag))
        cells.append(f"{st.median(v):.3f} ({min(v):.3f}..{max(v):.3f}, n={len(v)})" if v else "-")
    print(f"| {n} | " + " | ".join(cells) + " |")
