#!/usr/bin/env python3
"""Markdown tables for mplcp_reprofile_gs7.md from all_problems.json. Usage: report_all.py <all_problems.json> > tables.md"""
import json, statistics, sys
from collections import defaultdict

med = statistics.median
d = json.load(open(sys.argv[1]))
S = {"mplcp": "mplcp", "parametric_daqp": "pdaqp", "combinatorial_graph": "cgraph", "graph": "graph", "combinatorial": "comb", "geometric": "geom"}


def share(x, g):
    m = x["cg"]["mplcp"]
    return 100 * m["lev"].get(g, {}).get("Ir", 0) / m["tot"]["Ir"]


def area(x, a):
    m = x["cg"]["mplcp"]
    return 100 * m["areas"].get(a, {}).get("Ir", 0) / m["tot"]["Ir"]


def group_of(x):
    if "cg" in x:
        if share(x, "clip") >= 30:
            return "A"
        if share(x, "boxchain") >= 10:
            return "B"
        return "C"
    rows = x.get("deg", {}).get("mplcp", {}).get("rows", {})
    return "D" if rows else "?"


print("### Table 1: every problem (hardware counters, mplcp against its winner)\n")
print("| problem | params | regions | gs7 ratio | winner | cycles ratio (range) | instr ratio | IPC ratio | gap from instr / from CPI | nodes | what the profile shows | group |")
print("|---|---:|---:|---:|---|---|---:|---:|---|---|---|---|")
for p, x in d.items():
    h = x["hw"]
    gap = h["gap_cyc"]
    split = f"{100*h['ins_part']/gap:.0f}% / {100*h['cpi_part']/gap:.0f}%" if abs(gap) > 1e-9 else ""
    if abs(h["r_cyc"] - 1) < 0.0 or False:
        split = ""
    if "cg" in x:
        prof = f"clip {share(x,'clip'):.0f}%, box chain {share(x,'boxchain'):.0f}%, LP {area(x,'lp'):.0f}%, adjacent+rank1 {share(x,'adjacent')+share(x,'rank1+pivot'):.0f}%"
    elif "deg" in x and "mplcp" in x["deg"]:
        rows = x["deg"]["mplcp"]["rows"]
        top = sorted(rows.items(), key=lambda kv: -kv[1]["pct_t"])[:3]
        prof = "time: " + ", ".join(f"{k} {v['pct_t']:.0f}%" for k, v in top)
    else:
        prof = ""
    print(f"| {p} | {x['params']} | {x['regions']} | {x['gs7_ratio']:.3f} | {S[x['winner']]} | {h['r_cyc']:.3f} ({h['r_cyc_rng'][0]:.3f} to {h['r_cyc_rng'][1]:.3f}) | {h['r_ins']:.3f} | {h['r_ipc']:.3f} | {split} | {'/'.join(sorted(set(h['nodes'])))} | {prof} | {group_of(x)} |")

print("\n### Table 2: instruction excess by area (callgrind, k instructions per solve, mplcp minus winner; positive = mplcp costs more)\n")
print("| problem | mplcp Minstr | winner Minstr | neighbour search | region build | setup and other | copy | alloc | hash | total |")
print("|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|")
for p, x in d.items():
    if "cg" not in x:
        continue
    g = x["cg_groups"]
    w = [k for k in x["cg"] if k != "mplcp"][0]
    print(f"| {p} | {x['cg']['mplcp']['tot']['Ir']/1e6:.2f} | {x['cg'][w]['tot']['Ir']/1e6:.2f} | " + " | ".join(f"{g.get(k,0)/1e3:,.0f}" for k in ("neighbour", "build", "setup/other", "copy", "alloc", "hash")) + f" | {x['cg_dIr']/1e3:,.0f} |")

print("\n### Table 3: cache and branch behaviour (hardware, per 1000 instructions, mplcp / winner)\n")
print("| problem | branch miss | L1d miss | LLC miss | IPC |")
print("|---|---|---|---|---|")
for p, x in d.items():
    h = x["hw"]
    M, W = h["M"], h["W"]
    k = lambda m, e: 1000 * m[e] / m["ins"]
    print(f"| {p} | {k(M,'brmiss'):.2f} / {k(W,'brmiss'):.2f} | {k(M,'l1m'):.2f} / {k(W,'l1m'):.2f} | {k(M,'llc'):.2f} / {k(W,'llc'):.2f} | {M['ipc']:.2f} / {W['ipc']:.2f} |")

print("\n### Table 4: mplcp-only cost groups (share of mplcp instructions, callgrind)\n")
print("| problem | clip (mplcp_build) | box chain (boxlp) | adjacent | rank1 and pivots | build_region and unique rows | LP engine (shared) | allocator (all) | group |")
print("|---|---:|---:|---:|---:|---:|---:|---:|---|")
for p, x in d.items():
    if "cg" not in x:
        continue
    print(f"| {p} | {share(x,'clip'):.1f} | {share(x,'boxchain'):.1f} | {share(x,'adjacent'):.1f} | {share(x,'rank1+pivot'):.1f} | {share(x,'build_region'):.1f} | {area(x,'lp'):.1f} | {area(x,'alloc'):.1f} | {group_of(x)} |")

print("\n### Table 5: class shares of mplcp time for the larger problems (degen_profile, 1 repetition; 6a successful builds with radius below 1e-6, 6b other successful builds, 3x zero pivot, 5a failed builds, 7 bookkeeping)\n")
print("| problem | regions | 6b builds | 6a thin builds | zero pivot (3a to 3c) | failed builds (5a) | nondegenerate (1, 2x) | setup and bookkeeping |")
print("|---|---:|---:|---:|---:|---:|---:|---:|")
for p, x in d.items():
    if "deg" not in x or "mplcp" not in x["deg"]:
        continue
    r = x["deg"]["mplcp"]["rows"]
    s = lambda ks: sum(r[k]["pct_t"] for k in r if any(k == q or k.startswith(q) for q in ks))
    print(f"| {p} | {x['regions']} | {s(['6b']):.0f}% | {s(['6a']):.0f}% | {s(['3a','3b','3c']):.0f}% | {s(['5a']):.0f}% | {s(['1','2a','2b','2c']):.0f}% | {s(['7','8']):.0f}% |")

print("\n### Group statistics\n")
G = defaultdict(list)
for p, x in d.items():
    G[group_of(x)].append(p)
for g, ps in sorted(G.items()):
    hs = [d[p]["hw"] for p in ps]
    print(f"- group {g}: {len(ps)} problems; median cycles ratio {med(h['r_cyc'] for h in hs):.3f}, instr ratio {med(h['r_ins'] for h in hs):.3f}, IPC ratio {med(h['r_ipc'] for h in hs):.3f}: {', '.join(ps)}")
