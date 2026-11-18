#!/usr/bin/env python3
"""excess.py <hotspots.json> [--md]: mplcp (this census) minus the winner (goal-status-7 callgrind, winner code unchanged), by area, per problem and ranked.
Areas are those of the reprofile (bench/losers_gs7/analyze.py AREAS, first match wins), grouped as in analyze_all.py (neighbour = search, daqp, boxchain, lp, comb, pdaqp)."""
import csv, json, os, statistics, sys
from collections import defaultdict
med = statistics.median
HERE = os.path.dirname(os.path.abspath(__file__))
d = json.load(open(sys.argv[1]))
EX = d["excess"]
META = {r["problem"]: r for r in csv.DictReader(open(f"{HERE}/set.csv"))}
GROUP = {"search": "neighbour search", "daqp": "neighbour search", "boxchain": "neighbour search", "lp": "neighbour search", "comb": "neighbour search", "pdaqp": "neighbour search",
         "build": "region build", "alloc": "allocation", "copy": "copy (memcpy, memset)", "hash": "hashing", "setup": "setup and other", "other": "setup and other", "linalg": "setup and other"}
AREAS = ["neighbour search", "region build", "allocation", "copy (memcpy, memset)", "hashing", "setup and other"]
# finer split of the neighbour search, in the reprofile's area names
FINE = ["search", "boxchain", "lp", "daqp", "pdaqp", "comb"]


def grp(a):
    o = defaultdict(float)
    for k, v in a.items():
        o[GROUP[k]] += v
    return o


rows = []
for p, e in EX.items():
    if not e["winner"]:
        continue
    m, w = grp(e["mplcp_areas"]), grp(e["win_areas"])
    fm = dict(e["mplcp_areas"])
    fw = dict(e["win_areas"])
    rows.append(dict(p=p, g=META[p]["group"], w=e["winner"], mt=e["mplcp_tot"], wt=e["win_tot"], m=m, wa=w, fm=fm, fw=fw, lev=e["mplcp_lev"]))
if "--md" not in sys.argv:
    for r in rows:
        print(r["p"], r["g"], r["w"], "mplcp %.1fM winner %.1fM ratio %.3f" % (r["mt"] / 1e6, r["wt"] / 1e6, r["mt"] / r["wt"]),
              " ".join("%s %+.1f" % (a[:6], (r["m"].get(a, 0) - r["wa"].get(a, 0)) / 1e6) for a in AREAS))
    sys.exit()
