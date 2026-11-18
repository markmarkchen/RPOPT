#!/usr/bin/env python3
"""Figure 6 of the profile report with a thin segment for all three solvers, and Table masses-shares with thin columns for parametric_daqp and combinatorial.
usage: make_figure.py <masses_tables.json> <split.json> <out pdf> <out tab_masses_shares.tex>
Differences to bench/masses_profile/plot.py: parametric_daqp p6 and combinatorial c5 are split into thin (radius < 1e-6) and other with the cycles measured in the
instrumented solves (analyze.py); combinatorial c6 (builds that return no region) is drawn as failed builds (red), as mplcp's class 5a. parametric_daqp's builds that
return no region stay inside its p6 'other' segment (0.2% to 1.5% of its solve). Python with matplotlib (python3.10)."""
import json, sys
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

T = json.load(open(sys.argv[1]))["tables"]
SP = json.load(open(sys.argv[2]))
ORDER = [p for p in ["masses3_N2", "masses4_N2", "masses5_N2", "masses6_N2", "masses3_N4", "masses4_N3", "masses5_N3", "masses4_N4"] if p in T]
SEG = [
    ("construction", "construction, setup (initial region included)", "#8c8c8c"),
    ("bookkeeping", "bookkeeping, hashing, other", "#c9c9c9"),
    ("search", "facet scan, candidate generation, law and rank tests", "#4292c6"),
    ("z3ab", "zero pivot: scan, dependency, lookups (3a, 3b)", "#fdae6b"),
    ("z3c", "zero pivot: member tests (3c)", "#d94801"),
    ("feas", "feasibility tests (pd: DAQP and LP; comb: witness and LP)", "#e7298a"),
    ("fail", "failed region builds (builds that return no region)", "#cb181d"),
    ("thin", "successful builds of thin regions (radius < 1e-6)", "#006d2c"),
    ("build", "other successful region builds", "#41ab5d"),
]
MAP_M = {"1": "search", "2a": "search", "2b": "search", "2c": "search", "3a": "z3ab", "3b": "z3ab", "3c-found": "z3c", "3c-empty": "z3c", "4": "search", "5a-empty": "fail", "5a-singular": "fail", "5a-thin": "fail", "5a-undecided": "fail",
         "5a-other": "fail", "5b": "search", "6a": "thin", "6b": "build", "7": "bookkeeping", "8": "construction"}
MAP_P = {"p1": "construction", "p2": "search", "p3": "search", "p4": "feas", "p5": "feas", "p6": "build", "p7": "bookkeeping"}
MAP_C = {"c0": "construction", "c1": "search", "c2": "search", "c3": "feas", "c4": "feas", "c5": "build", "c6": "fail", "c7": "bookkeeping", "c8": "bookkeeping"}


def stack(rows, mp, thin_id=None, thin_ms=0.0):
    out = {}
    for r in rows:
        k = mp[r["id"]]
        out[k] = out.get(k, 0.0) + r["ms"]
    if thin_id:
        out["thin"] = out.get("thin", 0.0) + thin_ms
        out["build"] -= thin_ms
    return out


def bars(p):
    s = SP[p]
    return [stack(T[p]["mplcp"], MAP_M), stack(T[p]["pd"], MAP_P, "p6", s["pd"]["ms"]["thin"]), stack(T[p]["comb"], MAP_C, "c5", s["comb"]["ms"]["thin"])]


fig, axes = plt.subplots(2, 4, figsize=(10, 7.2))
axes = axes.ravel()
for ax, p in zip(axes, ORDER):
    for xi, vals in enumerate(bars(p)):
        bottom = 0.0
        for key, lab, col in SEG:
            v = vals.get(key, 0.0)
            if v > 0:
                ax.bar(xi, v, bottom=bottom, color=col, width=0.66, edgecolor="white", linewidth=0.4)
            bottom += v
        ax.text(xi, bottom, (f"{bottom:.0f}" if bottom >= 100 else f"{bottom:.3g}"), ha="center", va="bottom", fontsize=8.5)
    ax.set_xticks([0, 1, 2])
    ax.set_xticklabels(["mplcp", "pd", "comb"], fontsize=11)
    ax.set_title(f"{p}\n{T[p]['d']['regions']['mplcp']} regions", fontsize=11)
    ax.set_ylabel("ms per solve", fontsize=11)
    ax.tick_params(axis="y", labelsize=10)
    ax.set_ylim(0, ax.get_ylim()[1] * 1.1)
    for s_ in ("top", "right"):
        ax.spines[s_].set_visible(False)
for ax in axes[len(ORDER):]:
    ax.axis("off")
handles = [plt.Rectangle((0, 0), 1, 1, color=c) for _, _, c in SEG]
fig.legend(handles, [lab for _, lab, _ in SEG], loc="lower center", ncol=2, fontsize=10, frameon=False, title="classes (mplcp) and phases (pd, comb)", title_fontsize=11)
fig.tight_layout(rect=(0, 0.17, 1, 1))
fig.savefig(sys.argv[3])

# ---- table
tx = lambda s: s.replace("_", r"\_")
fm = lambda x: f"{x:.0f}" if abs(x) >= 100 else f"{x:.4g}"
cls = lambda rows, ids: sum(r["ms"] for r in rows if r["id"] in ids or any(r["id"].startswith(i + "-") for i in ids))
L = [r"\begin{tabular}{@{}lrrrrrrrrrrrrrrr@{}}", r"\toprule",
     r" & & \multicolumn{5}{c}{\texttt{mplcp}} & \multicolumn{4}{c}{\pd{}} & \multicolumn{4}{c}{\texttt{combinatorial}} \\",
     r"\cmidrule(lr){3-7}\cmidrule(lr){8-11}\cmidrule(lr){12-15}",
     r"instance & ms & thin & other & failed & zero & other & thin & other & DAQP & other & thin & other & no reg. & other \\",
     r" & (mplcp) & 6a & 6b & 5a & pivot & search & p6 & p6 & p4 & & c5 & c5 & c6 & \\", r"\midrule"]
for p in ORDER:
    m, pd, c = T[p]["mplcp"], T[p]["pd"], T[p]["comb"]
    tm, tp, tc = (sum(r["ms"] for r in x) for x in (m, pd, c))
    a6, b6, fl, zp = cls(m, ["6a"]), cls(m, ["6b"]), cls(m, ["5a"]), cls(m, ["3a", "3b", "3c"])
    pb, pq = cls(pd, ["p6"]), cls(pd, ["p4", "p5"])
    cb, cn = cls(c, ["c5"]), cls(c, ["c6"])
    pt, ct = SP[p]["pd"]["ms"]["thin"], SP[p]["comb"]["ms"]["thin"]
    f = lambda x, t: f"{100 * x / t:.1f}"
    L.append(" & ".join([f"\\texttt{{{tx(p)}}}", fm(T[p]["d"]["plain"]["mplcp"]), f(a6, tm), f(b6, tm), f(fl, tm), f(zp, tm), f(tm - a6 - b6 - fl - zp, tm),
                         f(pt, tp), f(pb - pt, tp), f(pq, tp), f(tp - pb - pq, tp), f(ct, tc), f(cb - ct, tc), f(cn, tc), f(tc - cb - cn, tc)]) + r" \\")
L += [r"\bottomrule", r"\end{tabular}"]
open(sys.argv[4], "w").write("\n".join(L) + "\n")
