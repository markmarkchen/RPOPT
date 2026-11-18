#!/usr/bin/env python3
"""Residual split by work class after removing the regions only mplcp finds. Usage: split.py <dir with l4l.json, resid.json>
Classes (ms, plain solve, two-factor rescale): builds (mplcp 6a+6b minus only-mplcp; pd p6), candidate search (mplcp classes 1 to 4 minus the expansion of
the only-mplcp regions; pd p1+p2+p7), rejection (mplcp failed builds 5a; pd p3 law, p4 DAQP, p5 LP verification), other (mplcp 7+8)."""
import json, sys

O = sys.argv[1]
r = json.load(open(f"{O}/resid.json"))
t = json.load(open(f"{O}/l4l.json"))
for p in r:
    x = r[p]
    pr = {k["id"]: k for k in t[p]["pd"]}
    only_b = sum(b["only_build_ms"] for b in x["bins"])
    only_x = sum(b["only_expand_ms"] for b in x["bins"])
    c = x["mplcp_classes_ms"]
    mb, ms_, mf, mo = c["builds"] - only_b, c["search"] - only_x, c["failed"], c["other"]
    pb, pg, pj = pr["p6"]["ms"], x["pd_gen_ms"], x["pd_rej_ms"]
    num = x["M"] - x["only_cost_ms"]
    print(f"\n{p}: mplcp without only-mplcp regions {num:.0f} ms vs pd {x['P']:.0f} ms (ratio {num / x['P']:.3f})")
    print(f"  builds (pd p6)                 mplcp {mb:7.0f}  pd {pb:7.0f}  diff {mb - pb:+7.0f}")
    print(f"  candidate search (pd p1,p2,p7) mplcp {ms_:7.0f}  pd {pg:7.0f}  diff {ms_ - pg:+7.0f}")
    print(f"  rejection (pd p3,p4,p5)        mplcp {mf:7.0f}  pd {pj:7.0f}  diff {mf - pj:+7.0f}   pd p3 {pr['p3']['ms']:.0f} p4 {pr['p4']['ms']:.0f} p5 {pr['p5']['ms']:.0f}; mplcp {({k: round(v) for k, v in x['failed_by_reason'].items()})}")
    print(f"  other                          mplcp {mo:7.0f}  pd       0  diff {mo:+7.0f}")
    print(f"  net {mb - pb + ms_ - pg + mf - pj + mo:+.0f} ms (= {num - x['P']:+.0f})  failed builds {100 * mf / x['M']:.1f}% of mplcp's solve, excess over pd rejection {mf - pj:+.0f} ms = {100 * (mf - pj) / x['M']:.1f}%")
    print("  bands, common regions, mplcp build+expand / pd p6-scaled:", [(b["bin"], round(b["mplcp_build_ms"] + b["mplcp_expand_ms"]), round(b["pd_ms"])) for b in x["bins"]])
    print("  bands, mplcp build only / pd:", [(b["bin"], round(b["mplcp_build_ms"]), round(b["pd_ms"])) for b in x["bins"]])
