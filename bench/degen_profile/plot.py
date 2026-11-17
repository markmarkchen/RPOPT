#!/usr/bin/env python3
"""Stacked bars per instance, mplcp next to parametric_daqp: plot.py <degen_tables.json> <png time> <png instr>.
Run with a Python that has matplotlib (laptop, python3.10)."""
import json, sys
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

T = json.load(open(sys.argv[1]))["tables"]
ORDER = ["pop_014", "pop_009", "pop_059", "pop_021", "pop_010", "pop_081", "pop_012"]
TITLE = {"pop_014": "pop_014 (19 regions)", "pop_009": "pop_009 (63)", "pop_059": "pop_059 (52)", "pop_021": "pop_021 (679)", "pop_010": "pop_010 (36)", "pop_081": "pop_081 (4)", "pop_012": "pop_012 (1047, control)"}

# stack order bottom to top; (key, label, colour)
SEG = [
    ("construction", "construction proper (pd: p1)", "#8c8c8c"),
    ("initial", "initial region (estimate)", "#525252"),
    ("bookkeeping", "bookkeeping, hashing, other", "#c9c9c9"),
    ("idx", "index-first, entry skip", "#9ecae1"),
    ("nd", "nondegenerate crossing", "#4292c6"),
    ("z3a", "zero pivot: scan, mu, signs", "#fdae6b"),
    ("z3b", "zero pivot: member lookups", "#fd8d3c"),
    ("z3c", "zero pivot: member tests", "#d94801"),
    ("tie", "ties: walks", "#8c6bb1"),
    ("near", "near-degenerate (failed builds)", "#cb181d"),
    ("build", "successful region builds", "#41ab5d"),
    ("pd_test", "pd: count, LICQ, Gram, law", "#fed976"),
    ("pd_daqp", "pd: DAQP, LP verification", "#e7298a"),
]
MAP_M = {"1": "idx", "2a": "nd", "2b": "nd", "2c": "nd", "3a": "z3a", "3b": "z3b", "3c-found": "z3c", "3c-empty": "z3c", "4": "tie", "5a": "near", "5b": "near", "6": "build", "7": "bookkeeping", "8a": "initial", "8b": "construction"}
MAP_P = {"p1": "construction", "p2": "pd_test", "p3": "pd_test", "p4": "pd_daqp", "p5": "pd_daqp", "p6": "build", "p7": "bookkeeping"}


def stack(rows, mp, field):
    out = {}
    for r in rows:
        k = mp[r["id"]]
        out[k] = out.get(k, 0.0) + r[field]
    return out


def draw(path, field, unit, scale):
    fig, axes = plt.subplots(2, 4, figsize=(10.5, 6.6))
    axes = axes.ravel()
    for ax, p in zip(axes, ORDER):
        m = stack(T[p]["mplcp"], MAP_M, field)
        q = stack(T[p]["pdaqp"], MAP_P, field)
        for xi, vals in enumerate((m, q)):
            bottom = 0.0
            for key, lab, col in SEG:
                v = vals.get(key, 0.0) / scale
                if v > 0:
                    ax.bar(xi, v, bottom=bottom, color=col, width=0.62, edgecolor="white", linewidth=0.4)
                bottom += v
            ax.text(xi, bottom, f"{bottom:.3g}", ha="center", va="bottom", fontsize=9)
        ax.set_xticks([0, 1])
        ax.set_xticklabels(["mplcp", "param.\nDAQP"], fontsize=9)
        ax.set_title(TITLE[p], fontsize=10)
        ax.set_ylabel(unit, fontsize=9)
        ax.tick_params(axis="y", labelsize=9)
        ax.set_ylim(0, ax.get_ylim()[1] * 1.08)
        for s in ("top", "right"):
            ax.spines[s].set_visible(False)
    leg = axes[-1]
    leg.axis("off")
    handles = [plt.Rectangle((0, 0), 1, 1, color=c) for _, _, c in SEG]
    leg.legend(handles, [lab for _, lab, _ in SEG], loc="center left", fontsize=8, frameon=False, title="classes (mplcp) and phases (pd)", title_fontsize=9)
    fig.tight_layout()
    fig.savefig(path, dpi=200)


draw(sys.argv[2], "ms", "ms per solve", 1.0)
draw(sys.argv[3], "ins", "million instructions per solve", 1e6)
