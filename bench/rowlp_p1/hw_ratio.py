#!/usr/bin/env python3
"""hw_ratio.py <hw dir> <problem>...: per problem the ratios of retired instructions and cycles per solve (mean of the three counter groups) of ROWLP=0, 1, 3 to main."""
import json, os, statistics as st, sys
d = sys.argv[1]
print("| problem | " + " | ".join(f"ROWLP={l} instr / cycles" for l in ("0", "1", "3")) + " | main instr (G) |")
print("|---|---|---|---|---|")
for n in sys.argv[2:]:
    r = {}
    for l in ("main", "0", "1", "3"):
        f = f"{d}/{n}.{l}.json"
        if os.path.exists(f):
            x = json.load(open(f))
            r[l] = (st.mean(x[g]["instructions"] for g in "ABC") / x["reps"], st.mean(x[g]["cycles"] for g in "ABC") / x["reps"])
    if "main" not in r:
        continue
    cell = lambda l: "%.4f / %.4f" % (r[l][0] / r["main"][0], r[l][1] / r["main"][1]) if l in r else "-"
    print("| %s | %s | %s | %s | %.2f |" % (n, cell("0"), cell("1"), cell("3"), r["main"][0] / 1e9))
