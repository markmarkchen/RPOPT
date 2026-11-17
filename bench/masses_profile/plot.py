#!/usr/bin/env python3
"""Stacked bars per problem, mplcp, parametric_daqp and combinatorial side by side: plot.py <masses_tables.json> <png time> <png instr>.
Run with a Python that has matplotlib (laptop, python3.10)."""
import json, sys
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

T = json.load(open(sys.argv[1]))["tables"]
ORDER = ["masses3_N2", "masses4_N2", "masses5_N2", "masses6_N2", "masses3_N4", "masses4_N3", "masses5_N3", "masses4_N4"]
ORDER = [p for p in ORDER if p in T]

SEG = [
    ("construction", "construction, setup (initial region included)", "#8c8c8c"),
    ("bookkeeping", "bookkeeping, hashing, other", "#c9c9c9"),
    ("search", "facet scan, candidate generation, law and rank tests", "#4292c6"),
    ("z3ab", "zero pivot: scan, dependency, lookups (3a, 3b)", "#fdae6b"),
    ("z3c", "zero pivot: member tests (3c)", "#d94801"),
    ("feas", "feasibility tests (pd: DAQP and LP; comb: witness and LP)", "#e7298a"),
    ("fail", "failed region builds", "#cb181d"),
    ("thin", "successful builds of thin regions (radius < 1e-6)", "#006d2c"),
    ("build", "successful region builds", "#41ab5d"),
]
MAP_M = {"1": "search", "2a": "search", "2b": "search", "2c": "search", "3a": "z3ab", "3b": "z3ab", "3c-found": "z3c", "3c-empty": "z3c", "4": "search", "5a-empty": "fail", "5a-singular": "fail", "5a-thin": "fail", "5a-undecided": "fail",
         "5a-other": "fail", "5b": "search", "6a": "thin", "6b": "build", "7": "bookkeeping", "8": "construction"}
MAP_P = {"p1": "construction", "p2": "search", "p3": "search", "p4": "feas", "p5": "feas", "p6": "build", "p7": "bookkeeping"}
MAP_C = {"c0": "construction", "c1": "search", "c2": "search", "c3": "feas", "c4": "feas", "c5": "build", "c6": "build", "c7": "bookkeeping", "c8": "bookkeeping"}


def stack(rows, mp, field):
    out = {}
    for r in rows:
        k = mp[r["id"]]
        out[k] = out.get(k, 0.0) + r[field]
    return out


def draw(path, field, unit, scale):
    fig, axes = plt.subplots(2, 4, figsize=(10, 7.2))
    axes = axes.ravel()
    for ax, p in zip(axes, ORDER):
        bars = [stack(T[p]["mplcp"], MAP_M, field), stack(T[p]["pd"], MAP_P, field), stack(T[p]["comb"], MAP_C, field)]
        for xi, vals in enumerate(bars):
            bottom = 0.0
            for key, lab, col in SEG:
                v = vals.get(key, 0.0) / scale
                if v > 0:
                    ax.bar(xi, v, bottom=bottom, color=col, width=0.66, edgecolor="white", linewidth=0.4)
                bottom += v
            ax.text(xi, bottom, (f"{bottom:.0f}" if bottom >= 100 else f"{bottom:.3g}"), ha="center", va="bottom", fontsize=8.5)
        d = T[p]["d"]
        ax.set_xticks([0, 1, 2])
        ax.set_xticklabels(["mplcp", "pd", "comb"], fontsize=11)
        ax.set_title(f"{p}\n{d['regions']['mplcp']} regions", fontsize=11)
        ax.set_ylabel(unit, fontsize=11)
        ax.tick_params(axis="y", labelsize=10)
        ax.set_ylim(0, ax.get_ylim()[1] * 1.1)
        for s in ("top", "right"):
            ax.spines[s].set_visible(False)
    for ax in axes[len(ORDER):]:
        ax.axis("off")
    handles = [plt.Rectangle((0, 0), 1, 1, color=c) for _, _, c in SEG]
    fig.legend(handles, [lab for _, lab, _ in SEG], loc="lower center", ncol=2, fontsize=10, frameon=False, title="classes (mplcp) and phases (pd, comb)", title_fontsize=11)
    fig.tight_layout(rect=(0, 0.17, 1, 1))
    fig.savefig(path, dpi=200)


draw(sys.argv[2], "ms", "ms per solve", 1.0)
draw(sys.argv[3], "ins", "million instructions per solve", 1e6)
