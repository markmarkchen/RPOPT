#!/usr/bin/env python3
"""Like-for-like gap of mplcp to parametric_daqp on masses4_N3, masses5_N3, masses4_N4.
Usage: analyze.py <data dir with prof/ and log/> <out dir>
Reuses bench/masses_profile/analyze.py (load, mplcp_items, pd_items, agg, fmt, missed). Writes l4l.json and prints the tables."""
import json, os, statistics, sys

here = os.path.dirname(os.path.abspath(__file__))
D, OUT = sys.argv[1], sys.argv[2]
sys.argv = [sys.argv[0], D, OUT]
sys.path.insert(0, os.path.join(here, "..", "masses_profile"))
import analyze as A  # noqa: E402

med = statistics.median
PROBS = ["masses4_N3", "masses5_N3", "masses4_N4"]
GS7 = {"masses4_N3": 1.272, "masses5_N3": 1.660, "masses4_N4": 1.300}
OLD_FULL = {"masses4_N3": 1.413, "masses5_N3": 1.787, "masses4_N4": 1.433}  # masses profile (goal-status-6 code), plain times
OLD_L4L = {"masses4_N3": 0.98, "masses5_N3": 1.05, "masses4_N4": 0.97}
OLD_SHARE = {"masses4_N3": 412 / 1333.79, "masses5_N3": 0.412, "masses4_N4": 0.321}

res = {}
for p in PROBS:
    runs = A.load(p)
    pm = [med([r["plainM"]["ms"], r["plainM2"]["ms"]]) for r in runs]
    pp = [r["plainP"]["ms"] for r in runs]
    d = {"runs": len(runs), "nodes": sorted({r["node"] for r in runs}), "load": [round(r["load0"]) for r in runs]}
    d["regions"] = {"mplcp": runs[0]["degM"]["regions"], "pd": runs[0]["degP"]["regions"]}
    d["plain"] = {"mplcp": med(pm), "pd": med(pp)}
    d["ratio_each"] = [m / q for m, q in zip(pm, pp)]
    d["full"] = med(d["ratio_each"])
    d["aa"] = med(r["plainM2"]["ms"] / r["plainM"]["ms"] for r in runs)
    d["aa_all"] = [r["plainM2"]["ms"] / r["plainM"]["ms"] for r in runs]
    d["mrows"], d["mex"] = A.agg([A.mplcp_items(r["degM"]["prof"], r["degM"]["reps_kept"]) for r in runs], "7")
    d["prows"], d["pex"] = A.agg([A.pd_items(r["degP"]["prof"], r["degP"]["reps_kept"]) for r in runs], "p7")
    for ex in (d["mex"], d["pex"]):
        ex["total_ms_instr"] = ex["total"][0] / ex["tsc"] / 1e6
    d["miss"] = A.missed(p, d["plain"]["mplcp"] / d["mex"]["total_ms_instr"], d["mex"]["tsc"], d["plain"]["mplcp"], d["mex"]["total"][0])
    res[p] = d

tables = {}
for p, d in res.items():
    m, q = d["miss"], d["miss"]
    tm, im = d["mex"]["total"]
    tp, ip = d["pex"]["total"]
    mr = A.fmt(d["mrows"], tm, im, d["plain"]["mplcp"])
    pr = A.fmt(d["prows"], tp, ip, d["plain"]["pd"])
    M, P = d["plain"]["mplcp"], d["plain"]["pd"]
    only_ms = m["only_mplcp_ms"]  # build + expansion of the regions only mplcp finds, scaled to the plain solve
    # (B) adds a pro rata share of the failed builds and certificate/probe work (classes 5a, 5b) by region count: an upper estimate of their search cost
    fail_ms = sum(x["ms"] for x in mr if x["id"].startswith("5a") or x["id"] == "5b")
    share = m["only_mplcp"] / m["mplcp_regions"]
    l4l_a = (M - only_ms) / P
    l4l_b = (M - only_ms - share * fail_ms) / P
    # (C) half of the thin only-mplcp regions' cost only (lower bound of the effect)
    thin_ms = m["only_mplcp_thin_ms"]
    l4l_c = (M - thin_ms) / P
    d["l4l"] = {"A": l4l_a, "B": l4l_b, "thin_only": l4l_c, "only_ms": only_ms, "only_share": only_ms / M, "fail_share_ms": share * fail_ms, "thin_ms": thin_ms}
    tables[p] = {"mplcp": mr, "pd": pr, "d": {k: v for k, v in d.items() if k not in ("mrows", "prows")}}

json.dump(tables, open(os.path.join(OUT, "l4l.json"), "w"), default=str, indent=1)

for p, d in res.items():
    m, l = d["miss"], d["l4l"]
    print(f"\n== {p}: nodes {d['nodes']} load {d['load']} runs {d['runs']}")
    print(f"regions mplcp {d['regions']['mplcp']} pd {d['regions']['pd']}; plain mplcp {d['plain']['mplcp']:.1f} ms, pd {d['plain']['pd']:.1f} ms")
    print(f"full ratio (median over alts) {d['full']:.3f} each {[round(x, 3) for x in d['ratio_each']]}  gs7 {GS7[p]}  A/A {d['aa']:.3f} {[round(x, 3) for x in d['aa_all']]}")
    print(f"only mplcp {m['only_mplcp']} (thin {m['only_mplcp_thin']}), only pd {m['only_pd']}, both {m['both']}")
    print(f"only-mplcp cost {l['only_ms']:.0f} ms = {100 * l['only_share']:.1f}% (old {100 * OLD_SHARE[p]:.1f}%); build {m['only_mplcp_build_ms']:.0f} expand {m['only_mplcp_expand_ms']:.0f}; thin part {l['thin_ms']:.0f}")
    print(f"like-for-like A {l['A']:.3f}, B (plus pro rata failed builds {l['fail_share_ms']:.0f} ms) {l['B']:.3f}, thin-only {l['thin_only']:.3f}; old {OLD_L4L[p]}")
    print(f"cost per region: both {m['both_ms_per_region']:.3f} ms, only mplcp {m['only_mplcp_ms_per_region']:.3f} ms; pd on both {m['pd_on_both_cyc'] / d['mex']['tsc'] / 1e6 * d['plain']['mplcp'] / d['mex']['total_ms_instr'] / m['both']:.3f} ms/region (same scale as mplcp)")
