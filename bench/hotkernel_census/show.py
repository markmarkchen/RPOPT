#!/usr/bin/env python3
"""show.py <hotspots.json> [group letters] [n]: plain-text view of the top hot spots (for reading before the tables are written)."""
import json, sys
d = json.load(open(sys.argv[1]))
gs = sys.argv[2] if len(sys.argv) > 2 else "ABCD"
n = int(sys.argv[3]) if len(sys.argv) > 3 else 25
for g in gs:
    print("== group", g)
    for i, h in enumerate(d["hotspots"][g][:n]):
        print("%2d %5.2f%% [%4.1f-%5.1f] n3=%d/%d trip=%s exec/call=%s %s %s:%d-%d %s callers=%s" % (
            i + 1, 100 * h["median"], 100 * h["lo_share"], 100 * h["hi_share"], h["n3"], h["n"],
            None if h["trip"] is None else round(h["trip"], 1), None if h["per_call"] is None else round(h["per_call"]),
            "S" if h["shared"] else "M", h["file"].replace("src/", ""), h["lo"], h["hi"], h["func"][:30],
            {k: round(v / 1e6, 1) for k, v in h["callers"].items()}))
