#!/usr/bin/env python3
"""Residual split by work class after removing the regions only mplcp finds. Usage: split.py <out dir with l4l.json, resid.json>"""
import json, sys

O = sys.argv[1]
r = json.load(open(f"{O}/resid.json"))
t = json.load(open(f"{O}/l4l.json"))
for p in r:
    x = r[p]
    mr = {k["id"]: k for k in t[p]["mplcp"]}
    pr = {k["id"]: k for k in t[p]["pd"]}
    only_b = sum(b["only_build_ms"] for b in x["bins"])
    only_x = sum(b["only_expand_ms"] for b in x["bins"])
    # regions only mplcp finds outside the four bins cannot exist (all radii are in some bin)
    c = x["mplcp_classes_ms"]
    mb, ms_, mf, mo = c["builds"] - only_b, c["search"] - only_x, c["failed"], c["other"]
    pb = pr["p6"]["ms"]
    ps = sum(pr[k]["ms"] for k in ("p2", "p3", "p4", "p5")) + pr["p1"]["ms"] + pr["p7"]["ms"]
    print(f"\n{p}: mplcp without only-mplcp regions {x['M'] - x['only_cost_ms']:.0f} ms vs pd {x['P']:.0f} ms (ratio {(x['M'] - x['only_cost_ms']) / x['P']:.3f})")
    print(f"  region builds   mplcp {mb:7.0f}  pd {pb:7.0f}  diff {mb - pb:+7.0f}")
    print(f"  search          mplcp {ms_:7.0f}  pd {ps:7.0f}  diff {ms_ - ps:+7.0f}   (pd: p1 p2 p3 p4 p5 p7 = {[round(pr[k]['ms'], 1) for k in ('p1', 'p2', 'p3', 'p4', 'p5', 'p7')]})")
    print(f"  failed builds   mplcp {mf:7.0f}  pd       0  diff {mf:+7.0f}   {({k: round(v) for k, v in x['failed_by_reason'].items()})}")
    print(f"  other           mplcp {mo:7.0f}  pd       0  diff {mo:+7.0f}")
    print(f"  sum diff {mb - pb + ms_ - ps + mf + mo:+.0f} ms  (= {x['M'] - x['only_cost_ms'] - x['P']:+.0f})")
    print(f"  only-mplcp removed: builds {only_b:.0f} search {only_x:.0f}")
    print("  successful-build work by band (common regions, mplcp build+expand / pd, ms):", [(b["bin"], round(b["mplcp_build_ms"] + b["mplcp_expand_ms"]), round(b["pd_ms"])) for b in x["bins"]])
