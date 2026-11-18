#!/usr/bin/env python3
"""Like-for-like correction and residual split. Usage: resid.py <data dir> <out dir>   (needs l4l.json and buckets.json in <out dir>, from analyze.py and buckets.py)

The per-region log comes from one extra solve with logging on. Its region costs are inflated against the unlogged solve (log strings, chain traces), so they are
never used as absolute times: each logged quantity is rescaled so that its total over all regions equals the unlogged class total of the median profile
(builds: classes 6a+6b; expansion: classes 1-4 and 5b; parametric_daqp: classes p2-p6). Shares between region groups come from the log, totals from the unlogged profile."""
import json, os, statistics, sys

here = os.path.dirname(os.path.abspath(__file__))
D, OUT = sys.argv[1], sys.argv[2]
sys.argv = [sys.argv[0], D, OUT]
sys.path.insert(0, os.path.join(here, "..", "masses_profile"))
import analyze as A  # noqa: E402

T = json.load(open(f"{OUT}/l4l.json"))
BKT = json.load(open(f"{OUT}/buckets.json"))
EDGES = [(0, 1e-6, "< 1e-6"), (1e-6, 1e-4, "1e-6..1e-4"), (1e-4, 1e-2, "1e-4..1e-2"), (1e-2, 1e99, ">= 1e-2")]
GS7 = {"masses4_N3": 1.272, "masses5_N3": 1.660, "masses4_N4": 1.300}
OLD = {"masses4_N3": 0.98, "masses5_N3": 1.05, "masses4_N4": 0.97}
res = {}
for p, t in T.items():
    d = t["d"]
    mr = {x["id"]: x for x in t["mplcp"]}
    pr = {x["id"]: x for x in t["pd"]}
    M, P = d["plain"]["mplcp"], d["plain"]["pd"]
    B, F, X, Pd = A.parse_log(f"{D}/log/{p}.mplcp.log")[0], None, None, None
    B, F, X, _ = A.parse_log(f"{D}/log/{p}.mplcp.log")
    _, _, _, Pd = A.parse_log(f"{D}/log/{p}.pd.log")
    # unlogged totals
    build_tot = mr["6a"]["ms"] + mr["6b"]["ms"]
    exp_tot = sum(mr[k]["ms"] for k in mr if k[0] in "1234" or k == "5b")
    fail_tot = sum(mr[k]["ms"] for k in mr if k.startswith("5a"))
    other_tot = mr["7"]["ms"] + mr["8"]["ms"]
    pd_tot = sum(pr[k]["ms"] for k in ("p2", "p3", "p4", "p5", "p6"))
    pd_other = pr["p1"]["ms"] + pr["p7"]["ms"]
    pd_gen = pr["p1"]["ms"] + pr["p2"]["ms"] + pr["p7"]["ms"]  # generation: construction, count/LICQ/Gram tests, candidate generation
    pd_rej = pr["p3"]["ms"] + pr["p4"]["ms"] + pr["p5"]["ms"]  # rejection: multiplier law, DAQP feasibility, LP verification
    tsc = d["mex"]["tsc"]
    # two build factors: the unlogged profile has thin (6a, radius < 1e-6) and other (6b) builds apart, so each band is rescaled to its own class total
    cyc = lambda ss: sum(B[s][0] for s in ss) / tsc / 1e6
    thin_s = [s for s in B if B[s][2] < A.THIN]
    oth_s = [s for s in B if B[s][2] >= A.THIN]
    fbt, fbo = mr["6a"]["ms"] / cyc(thin_s), mr["6b"]["ms"] / cyc(oth_s)
    fb = build_tot / cyc(list(B))  # the uniform factor of the first version, kept for comparison
    fx = exp_tot / (sum(v[0] for v in X.values()) / tsc / 1e6)
    fp = pr["p6"]["ms"] / (sum(v[0] for v in Pd.values()) / tsc / 1e6)  # parametric_daqp log scaled to p6 only (p2 to p5 are not per-region builds)
    b_ms = lambda s: B[s][0] / tsc / 1e6 * (fbt if B[s][2] < A.THIN else fbo)
    x_ms = lambda s: X.get(s, (0, 0))[0] / tsc / 1e6 * fx
    p_ms = lambda s: Pd[s][0] / tsc / 1e6 * fp
    only = [s for s in B if s not in Pd]
    both = [s for s in B if s in Pd]
    only_cost = sum(b_ms(s) + x_ms(s) for s in only)
    both_cost = sum(b_ms(s) + x_ms(s) for s in both)
    # failed builds: pro rata by region count is an assumption (the log has no parent of a failed candidate)
    fail_share_only = len(only) / len(B) * fail_tot
    l4l = (M - only_cost) / P
    l4l_f = (M - only_cost - fail_share_only) / P
    # bounds: by region count (every region costs the average) and by build cost only
    cnt_cost = len(only) / len(B) * (build_tot + exp_tot)
    r = {"full": d["full"], "gs7": GS7[p], "old": OLD[p], "l4l": l4l, "l4l_with_failed_share": l4l_f, "l4l_by_count": (M - cnt_cost) / P,
         "only_cost_ms": only_cost, "only_share_of_regions_cost": only_cost / (only_cost + both_cost), "inflation": {"fb_uniform": fb, "fb_thin": fbt, "fb_other": fbo, "fx": fx, "fp_p6": fp},
         "l4l_uniform_factor": (M - sum(B[s][0] / tsc / 1e6 * fb + x_ms(s) for s in only)) / P, "pd_gen_ms": pd_gen, "pd_rej_ms": pd_rej,
         "M": M, "P": P, "n_only": len(only), "n_both": len(both), "common_mplcp_ms": both_cost, "common_pd_ms": sum(p_ms(s) for s in both), "pd_total_regions_ms": pd_tot,
         "mplcp_classes_ms": {"builds": build_tot, "search": exp_tot, "failed": fail_tot, "other": other_tot}, "pd_classes_ms": {"p2_p6": pd_tot, "p1_p7": pd_other}}
    bins = []
    for lo, hi, lab in EDGES:
        ss = [s for s in both if lo <= B[s][2] < hi]
        so = [s for s in only if lo <= B[s][2] < hi]
        bins.append({"bin": lab, "n_common": len(ss), "n_only": len(so),
                     "mplcp_build_ms": sum(b_ms(s) for s in ss), "mplcp_expand_ms": sum(x_ms(s) for s in ss), "pd_ms": sum(p_ms(s) for s in ss),
                     "mplcp_build_kins": sum(B[s][1] for s in ss) / 1e3, "pd_kins": sum(Pd[s][1] for s in ss) / 1e3,
                     "only_build_ms": sum(b_ms(s) for s in so), "only_expand_ms": sum(x_ms(s) for s in so)})
    r["bins"] = bins
    # failed builds of mplcp by reason (unlogged profile): ms and share
    r["failed_by_reason"] = {k: mr[k]["ms"] for k in mr if k.startswith("5a")}
    r["failed_n"] = {k: mr[k]["n"] for k in mr if k.startswith("5a")}
    r["buckets"] = BKT[p]["M"]
    res[p] = r
    print(f"\n== {p}  M {M:.0f} ms  P {P:.0f} ms  full {d['full']:.3f} (gs7 {GS7[p]})")
    print(f"scale factors (unlogged / logged): builds thin {fbt:.3f} other {fbo:.3f} (uniform {fb:.3f}) expansion {fx:.3f} pd p6 {fp:.3f}; uniform-factor like-for-like {r['l4l_uniform_factor']:.3f}")
    print(f"only-mplcp regions {len(only)} cost {only_cost:.0f} ms ({100 * only_cost / M:.1f}% of the solve); common {len(both)} regions mplcp {both_cost:.0f} ms (build+expand) vs pd {r['common_pd_ms']:.0f} ms (pd p6 {pr['p6']['ms']:.0f})")
    print(f"like-for-like {l4l:.3f}; with pro rata failed share ({fail_share_only:.0f} ms) {l4l_f:.3f}; by region count (upper) {r['l4l_by_count']:.3f}; old {OLD[p]}")
    print(f"mplcp classes ms: builds {build_tot:.0f} search {exp_tot:.0f} failed {fail_tot:.0f} other {other_tot:.0f}; pd p1+p7 {pd_other:.0f}")
    for b in bins:
        pc = lambda x, n: x / n * 1000 if n else float("nan")
        print(f"  {b['bin']:11s} common {b['n_common']:5d}: mplcp build {pc(b['mplcp_build_ms'], b['n_common']):7.1f} + expand {pc(b['mplcp_expand_ms'], b['n_common']):6.1f} us/reg vs pd {pc(b['pd_ms'], b['n_common']):7.1f} us/reg; kins/reg {b['mplcp_build_kins'] / max(b['n_common'], 1):7.1f} vs {b['pd_kins'] / max(b['n_common'], 1):7.1f}; only {b['n_only']:5d} build {b['only_build_ms']:7.1f} expand {b['only_expand_ms']:6.1f} ms")
json.dump(res, open(f"{OUT}/resid.json", "w"), indent=1, default=str)
