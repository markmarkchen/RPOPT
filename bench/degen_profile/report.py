#!/usr/bin/env python3
"""report.py <degen_tables.json> <out.md>: markdown tables of the degeneracy profile (prose is added by hand around them)."""
import json, sys

J = json.load(open(sys.argv[1]))
T, CG, X, PS = J["tables"], J["cg"], J["extra"], J["presolve"]
ORDER = ["pop_014", "pop_009", "pop_059", "pop_021", "pop_010", "pop_081", "pop_012"]
ROLE = {"pop_014": "loser", "pop_009": "loser", "pop_059": "loser", "pop_021": "loser", "pop_010": "near boundary", "pop_081": "near boundary", "pop_012": "control"}


def f(x, n=3):
    return "-" if x != x else f"{x:.{n}f}"


def table(rows):
    out = ["| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item | TSC per instr |", "|---|---|---:|---:|---:|---:|---:|---:|---:|---:|"]
    for r in rows:
        n = r["n"]
        out.append(f"| {r['id']} | {r['label']} | {r['ms']:.4f} | {r['pct_t']:.1f} | {r['ins'] / 1e3:.1f} | {r['pct_i']:.1f} | {n:.1f} | {f(r['us_item'], 2) if n else '-'} | {f(r['ki_item'], 1) if n else '-'} | {f(r['tpi'], 2)} |")
    return "\n".join(out)


def gap(p):
    m = {r["id"]: r for r in T[p]["mplcp"]}
    q = {r["id"]: r for r in T[p]["pdaqp"]}
    s = lambda d, ks, k: sum(d[i][k] for i in ks if i in d)
    parts = [
        ("region builds, initial region included (6 + 8a / p6)", ["6", "8a"], ["p6"]),
        ("neighbour search and decisions (1 to 5 / p2 to p5)", ["1", "2a", "2b", "2c", "3a", "3b", "3c-found", "3c-empty", "4", "5a", "5b"], ["p2", "p3", "p4", "p5"]),
        ("construction proper (8b / p1)", ["8b"], ["p1"]),
        ("bookkeeping and other (7 / p7)", ["7"], ["p7"]),
    ]
    return [(lab, s(m, mk, "ms"), s(q, qk, "ms"), s(m, mk, "ins"), s(q, qk, "ins")) for lab, mk, qk in parts]


out = []
out.append("## Per instance: mplcp by class, parametric_daqp by phase\n")
for p in ORDER:
    d = T[p]["d"]
    out.append(f"### {p} ({ROLE[p]}; {d['regions']} regions; mplcp {d['plain_mplcp_ms']:.3f} ms, parametric_daqp {d['plain_pdaqp_ms']:.3f} ms uninstrumented)\n")
    out.append(f"mplcp, {T[p]['mi'] / 1e3:.0f} kinstr per solve:\n")
    out.append(table(T[p]["mplcp"]))
    out.append(f"\nparametric_daqp, {T[p]['pi'] / 1e3:.0f} kinstr per solve:\n")
    out.append(table(T[p]["pdaqp"]))
    out.append("")
out.append("## Totals per solve\n")
out.append("TSC per instr = TSC ticks (2.445 GHz) of the uninstrumented median solve over the counted instructions; the cores may run above the TSC rate, so read it as a ratio between solvers, not as a core CPI.\n")
out.append("| instance | mplcp ms | pd ms | time ratio | mplcp kinstr | pd kinstr | instr ratio | TSC per instr, mplcp | TSC per instr, pd |")
out.append("|---|---:|---:|---:|---:|---:|---:|---:|---:|")
for p in ORDER:
    d = T[p]["d"]
    out.append(f"| {p} | {d['plain_mplcp_ms']:.3f} | {d['plain_pdaqp_ms']:.3f} | {d['plain_mplcp_ms'] / d['plain_pdaqp_ms']:.3f} | {T[p]['mi'] / 1e3:.0f} | {T[p]['pi'] / 1e3:.0f} | {T[p]['mi'] / T[p]['pi']:.3f} | {d['plain_mplcp_ms'] * 2445.39 * 1e3 / T[p]['mi']:.3f} | {d['plain_pdaqp_ms'] * 2445.39 * 1e3 / T[p]['pi']:.3f} |")
out.append("")
out.append("## Gap decomposition (mplcp minus parametric_daqp, per solve)\n")
out.append("| instance | part | mplcp ms | pd ms | diff ms | mplcp kinstr | pd kinstr | diff kinstr |")
out.append("|---|---|---:|---:|---:|---:|---:|---:|")
for p in ORDER:
    for lab, a, b, ai, bi in gap(p):
        out.append(f"| {p} | {lab} | {a:.4f} | {b:.4f} | {a - b:+.4f} | {ai / 1e3:.0f} | {bi / 1e3:.0f} | {(ai - bi) / 1e3:+.0f} |")
out.append("\nIn the decomposition, mplcp's first region (8a) is counted with its builds, because `parametric_daqp` builds its first region inside p6 (mplcp has one build fewer than regions in class 6). The initial region (8a) is the callgrind inclusive Ir of `initial_region` per solve; its time is an estimate (instructions times class 8's TSC per instruction). The listing cannot separate the start-point search from the build inside `initial_region`. `parametric_daqp` builds its first region inside the loop (p6), so the fair comparison is 8a against p1's initial set plus one average p6 build:\n")
out.append("| instance | 8a ms (est.) | 8a kinstr | p1 ms | one average p6 build ms | p1 + build ms | p1 + build kinstr | diff ms | diff kinstr |")
out.append("|---|---:|---:|---:|---:|---:|---:|---:|---:|")
for p in ORDER:
    m = {r["id"]: r for r in T[p]["mplcp"]}
    q = {r["id"]: r for r in T[p]["pdaqp"]}
    if not m["8a"]["ins"]:
        out.append(f"| {p} | not resolved | not resolved | {q['p1']['ms']:.4f} | - | - | - | - | - |")
        continue
    b_ms = q["p6"]["ms"] / q["p6"]["n"]
    b_in = q["p6"]["ins"] / q["p6"]["n"]
    out.append(f"| {p} | {m['8a']['ms']:.4f} | {m['8a']['ins'] / 1e3:.0f} | {q['p1']['ms']:.4f} | {b_ms:.4f} | {q['p1']['ms'] + b_ms:.4f} | {(q['p1']['ins'] + b_in) / 1e3:.0f} | {m['8a']['ms'] - q['p1']['ms'] - b_ms:+.4f} | {(m['8a']['ins'] - q['p1']['ins'] - b_in) / 1e3:+.0f} |")
out.append("\n## Overhead of the instrumentation\n")
out.append("| instance | uninstrumented mplcp ms | instrumented / plain, mplcp | uninstrumented pd ms | instrumented / plain, pd | A/A (mplcp) | node, load | instr per solve: counter / callgrind (mplcp) |")
out.append("|---|---:|---:|---:|---:|---:|---|---:|")
for p in ORDER:
    d = T[p]["d"]
    cg = CG[p]["M"].get("rpopt::algorithms::mplcp::solve_with_dedupe", 0) / 5
    ratio = X[p]["m"]["total"][1] / cg if cg else float("nan")
    out.append(f"| {p} | {d['plain_mplcp_ms']:.3f} | {d['ovM']:.3f} | {d['plain_pdaqp_ms']:.3f} | {d['ovP']:.3f} | {d['aa']:.3f} | {','.join(d['nodes'])}, {min(d['load'])}-{max(d['load'])} | {ratio:.3f} |")
out.append("\n## Callgrind cross-check (kinstr per solve; 5 solves per run, inclusive Ir)\n")
out.append("| instance | solver | counter total | callgrind solve | counter builds | callgrind builds | counter facet loop | callgrind expand_candidates | counter member tests | callgrind member tests or Daqp |")
out.append("|---|---|---:|---:|---:|---:|---:|---:|---:|---:|")
for p in ORDER:
    c = CG[p]["M"]
    g = lambda k: c.get("rpopt::algorithms::mplcp::" + k, 0) / 5 / 1e3
    mrows = {r["id"]: r for r in T[p]["mplcp"]}
    bi = mrows["5a"]["ins"] + mrows["6"]["ins"]
    out.append(f"| {p} | mplcp | {X[p]['m']['total'][1] / 1e3:.0f} | {g('solve_with_dedupe'):.0f} | {bi / 1e3:.0f} | {g('build_cand'):.0f} | {X[p]['m']['facet_ins'] / 1e3:.0f} | {g('expand_candidates'):.0f} | {X[p]['m']['test_ins'] / 1e3:.0f} | {g('rank1_members_flat'):.0f} |")
    c = CG[p]["P"]
    qrows = {r["id"]: r for r in T[p]["pdaqp"]}
    dq = (c.get("rpopt::algorithms::pdaqp::daqp::Daqp::run", 0) + c.get("rpopt::algorithms::pdaqp::daqp::Daqp::resume", 0)) / 5 / 1e3
    out.append(f"| {p} | parametric_daqp | {X[p]['p']['total'][1] / 1e3:.0f} | {c.get('rpopt::algorithms::solve_mpqp_with', 0) / 5 / 1e3:.0f} | {qrows['p6']['ins'] / 1e3:.0f} | {c.get('rpopt::mpqp_utils::gen_cr_from_kkt', 0) / 5 / 1e3:.0f} | - | - | {qrows['p4']['ins'] / 1e3:.0f} | {dq:.0f} |")
out.append("\n## Presolve: implied rows removed, and what the removal saves\n")
out.append("| instance | rows removed / before | mplcp ms off | mplcp ms on | off / on | regions off / on | pd ms off | pd ms on | off / on | constructor added by presolve, ms |")
out.append("|---|---|---:|---:|---:|---|---:|---:|---:|---:|")
for p in ORDER:
    e = PS[p]
    out.append(f"| {p} | {e['removed']} / {e['before']} | {e['M0']:.3f} | {e['M1']:.3f} | {e['ratio_M']:.3f} | {e['M0_regions']} / {e['M1_regions']} | {e['P0']:.3f} | {e['P1']:.3f} | {e['ratio_P']:.3f} | {e['added_ms']:.3f} |")
e = PS["pop_059"]
out.append("\npop_059 by class, presolve off against on (mplcp, per solve):\n")
out.append("| id | class | items off | items on | kinstr off | kinstr on |")
out.append("|---|---|---:|---:|---:|---:|")
cur = []
for b in T["pop_059"]["mplcp"]:
    if b["id"] == "8a":
        cur.append(dict(b))
    elif b["id"] == "8b":
        cur[-1].update(id="8", label="construction inside the solve (8a + 8b)", n=cur[-1]["n"] + b["n"] if False else b["n"], ins=cur[-1]["ins"] + b["ins"])
    else:
        cur.append(b)
for a, b in zip(e["rows_off"], cur):
    out.append(f"| {a[0]} | {a[1]} | {a[2]:.1f} | {b['n']:.1f} | {a[4] / 1e3:.0f} | {b['ins'] / 1e3:.0f} |")
out.append(f"| | total | | | {e['total_off'][1] / 1e3:.0f} | {T['pop_059']['mi'] / 1e3:.0f} |")
open(sys.argv[2], "w").write("\n".join(out) + "\n")
