#!/usr/bin/env python3
"""Manifests for the widened set (set.csv minus the five detailed problems): man_hwall.txt, man_cgall.txt, man_degall.txt, and the problem list for sync.
Thresholds: small = mplcp solve up to 3000 ms (hw: three labels; callgrind runs when both solvers take up to 3000 ms)."""
import csv, os
d = os.path.dirname(os.path.abspath(__file__))
done = {"pop_014", "pop_021", "pop_059", "pop_009", "pop_010"}
rows = [r for r in csv.DictReader(open(f"{d}/set.csv")) if r["problem"] not in done]
hw, cg, deg, names = [], [], [], []
for r in rows:
    p, ms, ratio, w = r["problem"], float(r["mplcp_ms"]), float(r["ratio"]), r["winner"]
    wms = ms / ratio
    names.append(p)
    mode = "small" if ms <= 3000 else "large"
    for a in (1, 2, 3):
        hw.append(f"{p} {a} {w} {mode}")
    if max(ms, wms) <= 3000:
        n = max(1, min(20, int(2000 / max(ms, wms))))
        cg.append(f"{p} mplcp {n}")
        cg.append(f"{p} {w} {n}")
    else:
        deg.append(f"{p} mplcp 1")
        if w in ("parametric_daqp", "combinatorial"):
            deg.append(f"{p} {w} 1")
open(f"{d}/man_hwall.txt", "w").write("\n".join(hw) + "\n")
open(f"{d}/man_cgall.txt", "w").write("\n".join(cg) + "\n")
open(f"{d}/man_degall.txt", "w").write("\n".join(deg) + "\n")
open(f"{d}/names_all.txt", "w").write("\n".join(names) + "\n")
print(len(names), "problems;", len(hw), "hw tasks;", len(cg), "callgrind tasks (per mode);", len(deg), "degen tasks")
