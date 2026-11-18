#!/usr/bin/env python3
"""time_summary.py <raw time dir> <setting>...: counts of problems whose paired time ratio (setting / main) is significantly below or above 1 (exact Wilcoxon,
two-sided p <= 0.05, 9 or 7 tasks, so the smallest attainable p is 0.004 or 0.016), the same for the A/A column, the median ratio of the problems with
a significant gain, and the largest gain and loss."""
import collections, glob, json, math, statistics as st, sys
sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
d = sys.argv[1]
sets = sys.argv[2:]
src = open(__import__("os").path.join(__import__("os").path.dirname(__import__("os").path.abspath(__file__)), "time_analyze.py")).read().split("rat = collections.defaultdict")[0]
ns = {}
exec(compile(src.replace("d, md = sys.argv[1], sys.argv[2]", "d, md = '', ''").replace("sets = sys.argv[3:]", "sets = []"), "ta", "exec"), ns)
wil = ns["wilcoxon"]
rat = collections.defaultdict(list)
for f in glob.glob(d + "/*.json"):
    r = json.load(open(f))
    for lab in ["main#2"] + sets:
        if lab in r["times"] and "main" in r["times"]:
            rat[(r["name"], lab)].append(r["times"][lab] / r["times"]["main"])
for lab in ["main#2"] + sets:
    rows = {n: v for (n, l), v in rat.items() if l == lab}
    down = sorted((st.median(v), n) for n, v in rows.items() if st.median(v) < 1 and wil([math.log(x) for x in v]) <= 0.05)
    up = sorted((st.median(v), n) for n, v in rows.items() if st.median(v) > 1 and wil([math.log(x) for x in v]) <= 0.05)
    print(f"{lab}: {len(rows)} problems; significantly faster {len(down)} (median ratio {st.median(x for x, _ in down) if down else float('nan'):.3f}, best {down[0] if down else None}); "
          f"significantly slower {len(up)} (worst {up[-1] if up else None}, ratios {[f'{n} {x:.3f}' for x, n in up]})")
