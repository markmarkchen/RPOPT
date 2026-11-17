#!/usr/bin/env python3
"""Markdown tables from results.json (analyze.py output). usage: tables.py <results.json>"""
import json, sys, statistics as st

R = json.load(open(sys.argv[1]))
ORDER = ["pop_014", "pop_009", "pop_021", "rand_t6_x5_m20_s0", "pop_053", "pop_017", "pop_097", "masses3_N2", "rand_t8_x5_m20_s1", "masses4_N2", "masses4_N3", "masses4_N4", "masses5_N3", "masses6_N2"]
P = [p for p in ORDER if p in R]


def g(o, k, d=float("nan")):
    v = o.get(k, d)
    return d if v is None else v


def pct(x, tot):
    return f"{100 * x / tot:.1f}" if tot and x == x else "n/a"


def t(title, head, rows):
    print(f"\n{title}\n")
    print("| " + " | ".join(head) + " |")
    print("|" + "|".join(":--" if i == 0 else "--:" for i in range(len(head))) + "|")
    for r in rows:
        print("| " + " | ".join(str(x) for x in r) + " |")


def solve(o):
    return o["solve_ms_census"]


# overview
t("Overview", ["problem", "nt", "regions", "fresh candidates", "plain solve ms", "census solve ms (census work removed)", "post-Cheb build ms (% of solve)", "Chebyshev ms (%)", "box chain ms (%)", "row LPs ms (%)", "row LPs (count)"],
  [[p, R[p]["nt"], R[p]["regions"], R[p]["cands"], f"{R[p]['plain_ms']:.2f}", f"{solve(R[p]):.2f}", f"{R[p]['post_ms_all_built']:.1f} ({pct(R[p]['post_ms_all_built'], solve(R[p]))})", f"{R[p]['i1_cheb_total_ms']:.1f} ({pct(R[p]['i1_cheb_total_ms'], solve(R[p]))})", f"{R[p]['box_ms']:.1f} ({pct(R[p]['box_ms'], solve(R[p]))})", f"{R[p]['rlp_ms']:.1f} ({pct(R[p]['rlp_ms'], solve(R[p]))})", int(R[p]["n_rlp"])] for p in P])

# idea 1
rows = []
for p in P:
    o = R[p]
    c = o["cls"]
    n = lambda k: c.get(k, {}).get("n", 0)
    rows.append([p, n("case1_toggle"), n("case1_basis"), n("rank1_member"), n("walk_leaf"), n("across_probe") + n("resolve_fallback") + n("uncertified"), o["cert_n"], o["cert_built"], o["cert_fail"], f"{100 * o['cert_fail'] / max(1, o['cert_n']):.1f}"])
t("Idea 1: candidates by certificate class, and certified candidates that did not build", ["problem", "(i) Case 1 toggle", "(i') Case 1 basis only", "(ii) rank-1 member", "(iii) walk leaf", "uncertified", "certified", "built", "not built", "% not built"], rows)
rows = []
for p in P:
    o = R[p]
    s = solve(o)
    rows.append([p, f"{o['i1_cheb_certified_built_ms']:.2f}", f"{o['i1_cheb_replaceable_ms']:.2f} ({pct(o['i1_cheb_replaceable_ms'], s)})", f"{100 * o['across_ok_frac']:.0f}", f"{o['across_ratio_med']:.2f}", f"{o['i1_retry_cert_ms']:.2f}", f"{o['i1_fail_cert_ms']:.2f} ({pct(o['i1_fail_cert_ms'], s)})"])
t("Idea 1: what a certificate could save", ["problem", "Chebyshev ms of certified built", "of which the across point is interior: ms (% of solve)", "% of certified built with interior across point", "median across margin / radius", "retry ms of certified", "ms spent on certified that did not build (% of solve)"], rows)

# idea 2
rows = []
for p in P:
    o = R[p]
    q = o["i2_share_quart"]
    rows.append([p, f"{o['i2_share_mean']:.3f}", " / ".join(f"{x:.2f}" for x in q), f"{o['i2_share_F']:.3f}", f"{o['i2_share_B']:.3f}", f"{o['i2_share_pend']:.3f}", f"{o['i2_nontheta_mean']:.1f}", f"{o['i2_known_per_build']:.2f}", f"{o['i5_fifo_known']:.2f}", f"{o['i2_ceiling']:.2f}", o["i2_F_missing"], f"{int(o['i2_pred_miss'])} / {int(o['i2_n_pred'])}", int(o["i2_id_wrong"]), o["i2_regions_with_miss"]])
t("Idea 2: share of a built region's non-Theta facets known at build time", ["problem", "mean share (all builds)", "quartiles of build order Q1 / Q2 / Q3 / Q4", "crossing facet only", "neighbour-shared (Seen built)", "pending sibling", "non-Theta facets per region", "known per build (measured)", "known per build (FIFO replay)", "ceiling: final toggle-neighbours / facets", "crossing facet absent from child", "predicted but absent / predicted", "of which same constraint, other hyperplane", "regions with a miss"], rows)
rows = []
for p in P:
    o = R[p]
    s = solve(o)
    if not o.get("k_lp_n") and not o["lp_path_regions"]:
        rows.append([p, "clip path (no row LPs)"] + [""] * 6)
        continue
    rows.append([p, int(o["n_rlp"]), int(o["k_lp_n"]), f"{o['k_lp_n'] / max(1, o['n_rlp']) * 100:.1f}", f"{o['k_lp_ms']:.2f} ({pct(o['k_lp_ms'], s)})", f"{o['k_lp_instr'] / max(1, o['rlp_instr']) * 100:.1f}", f"{o['k_lp_piv']:.0f}", f"{o['rlp_ms']:.1f}"])
t("Idea 2: per-row LPs that a known facet would have spared", ["problem", "row LPs", "on a known facet", "% of row LPs", "their time ms (% of solve)", "% of row-LP instructions", "pivots", "all row LPs ms"], rows)

# idea 3
rows = []
for p in P:
    o = R[p]
    if "sh_n" not in o or not o.get("sh_n"):
        continue
    s = solve(o)
    f = lambda k: o.get(k, float("nan"))
    rows.append([p, o["sh_n"], f"{o['sh_post_ms']:.2f}", f"{f('sh_v0_cyc_ratio'):.2f}", f"{f('sh_v1_cyc_ratio'):.2f}", f"{f('sh_v1_instr_ratio'):.2f}", f"{o['sh_v1_lps'] / max(1, o['sh_n']):.1f}", f"{o['sh_v1_lp_rows_avg']:.1f}", f"{o['sh_real_rows_in'] / max(1, o['sh_n']):.1f}", f"{o['sh_v1_piv'] / max(1, o['sh_n']):.0f}", f"{o['sh_real_post_piv'] / max(1, o['sh_n']):.0f}"])
t("Idea 3: Clarkson from the centre replacing the whole post-Chebyshev phase (box chain + row tests, or vertex clip). Ratios are shadow cost / real cost (above 1 = slower)", ["problem", "regions shadowed", "real phase ms", "unseeded cycles ratio", "seeded cycles ratio", "seeded instructions ratio", "seeded LPs per region", "LP rows (mean)", "rows per region", "seeded pivots per region", "real pivots per region (row LPs + box engine)"], rows)
rows = []
for p in P:
    o = R[p]
    if not o.get("sh_v2_lps"):
        continue
    s = solve(o)
    rows.append([p, f"{o['sh_real_rlp_ms']:.2f}", f"{o['sh_v2_ms']:.2f}", f"{1 - o['i3h_saving_frac_of_rlp']:.2f}", f"{o['i3h_instr_ratio']:.2f}", f"{o['i3h_lp_ratio']:.3f}", f"{o['i3h_piv_ratio']:.2f}", f"{o['i3h_saving_ms']:.1f} ({pct(o['i3h_saving_ms'], s)}%)", f"{int(o['sh_v2_miss'])} ({int(o['sh_v2_weak'])} weak) / {int(o['sh_v2_extra'])} / {o['sh_v2_regions_mismatch']} of {o['sh_n']}", f"{int(o['sh_real_fac'])}", f"{int(o['sh_seeds'])} ({int(o['sh_seed_wrong'])} wrong)"])
t("Idea 3, hybrid: keep the real box chain and free row decisions, replace the per-row LPs by Clarkson LPs over the facets found so far (seeded with the known facets)", ["problem", "real row LP ms (shadowed regions)", "Clarkson ms", "cost ratio (cycles)", "instructions ratio", "LP count ratio", "pivot ratio", "saving (ms, % of solve)", "facets missed (weak) / extra / regions with a mismatch", "real facets", "seeds"], rows)

# idea 4
rows = []
for p in P:
    o = R[p]
    if "i4_n" not in o or not o.get("i4_n"):
        continue
    n = o["i4_n"]
    rows.append([p, n, f"{o['i4_steps_cold'] / n:.1f}", f"{o['i4_steps_start'] / n:.1f}", f"{o['i4_steps_actual'] / n:.1f}", f"{o['i4_eng_cold'] / n:.2f}", f"{o['i4_eng_actual'] / n:.2f}", f"{o['i4_ms_cold']:.2f} / {o['i4_ms_start']:.2f} / {o['i4_ms_actual']:.2f}", f"{100 * o['i4_pb_feas'] / max(1, o['i4_pb_total']):.0f}"])
t("Idea 4: box chain steps per region: fully cold, started at the parent's vertex on the shared facet, and as built (with the parent plan)", ["problem", "regions", "steps cold", "steps with start", "steps as built", "engine LPs cold", "engine LPs as built", "ms cold / start / as built", "% of parent's 2n box points feasible in the child"], rows)

# idea 5
rows = []
for p in P:
    o = R[p]
    if "i5_fifo_known" not in o:
        continue
    rows.append([p, f"{o['i5_fifo_known']:.3f}", f"{o['i5_most_built_first_known']:.3f}", f"{o['i5_lifo_known']:.3f}", f"{o['i5_fifo_share']:.3f}", f"{o['i5_most_built_first_share']:.3f}", f"{o['i5_lifo_share']:.3f}"])
t("Idea 5: replay of the build order on the final adjacency graph (built neighbours known at build time, per build; and over the neighbour count)", ["problem", "FIFO known/build", "most-built-first known/build", "LIFO known/build", "FIFO share", "most-built-first share", "LIFO share"], rows)

# idea 1 failures by outcome and exit
rows = []
for p in P:
    o = R[p]
    h = o["cert_fail_hist"]
    if not h:
        continue
    agg = {}
    for k, v in h.items():
        c, out, ex = k.split("|")
        key = out + (" (" + ex + ")" if ex != "-" else "")
        agg[key] = agg.get(key, 0) + v["n"]
    rows.append([p, o["cert_fail"], "; ".join(f"{k}: {n}" for k, n in sorted(agg.items(), key=lambda kv: -kv[1]))])
t("Idea 1: certified candidates that did not build, by outcome and exit of the build", ["problem", "not built", "outcome (exit): count"], rows)
rows = []
for p in P:
    o = R[p]
    c = o["cls"]
    for k in ("case1_toggle", "case1_basis", "rank1_member", "walk_leaf"):
        if k in c and c[k]["n"] and any(x != "built" and x != "rescued" for x in c[k]["out"]):
            rows.append([p, k, c[k]["n"], "; ".join(f"{a}: {b}" for a, b in sorted(c[k]["out"].items(), key=lambda kv: -kv[1])), f"{c[k]['cheb_cold']}", f"{c[k]['retried']}"])
t("Idea 1: outcomes by certificate class", ["problem", "class", "candidates", "outcomes", "needed a cold Chebyshev LP", "retried with the active-set law"], rows)
