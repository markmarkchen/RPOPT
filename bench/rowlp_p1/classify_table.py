#!/usr/bin/env python3
"""classify_table.py <cls dir>: per case (program, variant, setting) the counts of gained / lost active sets against setting 0, and per set the radius, QP verdict at the
Chebyshev centre, the number of regions of the setting-0 solution, of the setting's solution and of the reference solvers that contain the centre."""
import glob, json, os, sys
d = sys.argv[1]
tot = {}
for f in sorted(glob.glob(d + "/*.summary")):
    s = json.loads(open(f).read().strip().splitlines()[-1])
    tag = os.path.basename(f)[:-8]
    rows = [json.loads(l) for l in open(f[:-8] + ".jsonl")]
    print("### %s: regions %d -> %d, gained %d, lost %d" % (tag, s["regions0"], s["regions"], s["gained"], s["lost"]))
    for r in rows:
        refs = ", ".join("%s %s" % (k[11:], v) for k, v in sorted(r.items()) if k.startswith("covered_by_") and k not in ("covered_by_setting0", "covered_by_setting"))
        qp = r.get("qp", {}).get("verdict", "-")
        rad = r.get("radius")
        print("  %-6s set size %2d radius %s QP %s | covered by setting0 %s, by setting %s%s" % (r["tag"], len(r["set"]), "none" if rad is None else "%.2e" % rad, qp, r.get("covered_by_setting0", "-"), r.get("covered_by_setting", "-"), (", " + refs) if refs else ""))
        key = (s["setting"], r["tag"], qp)
        tot[key] = tot.get(key, 0) + 1
print()
for k, v in sorted(tot.items()):
    print("setting %d %s, QP %s: %d" % (k[0], k[1], k[2], v))
