#!/usr/bin/env python3
"""report.py <masses_tables.json> <out.md>: the markdown tables of the masses profile (the prose is written by hand around them)."""
import json, sys

J = json.load(open(sys.argv[1]))
T, CG = J["tables"], J["cg"]
ORDER = [p for p in ["masses3_N2", "masses4_N2", "masses5_N2", "masses6_N2", "masses3_N4", "masses4_N3", "masses5_N3", "masses4_N4"] if p in T]


def f(x, n=3):
    return "-" if x != x else f"{x:.{n}f}"


def table(rows):
    out = ["| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item |", "|---|---|---:|---:|---:|---:|---:|---:|---:|"]
    for r in rows:
        n = r["n"]
        out.append(f"| {r['id']} | {r['label']} | {r['ms']:.3f} | {r['pct_t']:.1f} | {r['ins'] / 1e3:.0f} | {r['pct_i']:.1f} | {n:.0f} | {f(r['us_item'], 2) if n else '-'} | {f(r['ki_item'], 1) if n else '-'} |")
    return "\n".join(out)


def S(rows, ids, k):
    d = {r["id"]: r for r in rows}
    return sum(d[i][k] for i in ids if i in d)


M_SEARCH = ["1", "2a", "2b", "2c", "3a", "3b", "3c-found", "3c-empty", "4", "5b"]
M_FAIL = ["5a-empty", "5a-singular", "5a-thin", "5a-undecided", "5a-other"]


def gap_pd(p):
    m, q = T[p]["mplcp"], T[p]["pd"]
    parts = [
        ("successful region builds (6a, 6b / p6)", ["6a", "6b"], ["p6"]),
        ("failed region builds (5a / -)", M_FAIL, []),
        ("neighbour search and decisions (1 to 4, 5b / p2 to p5)", M_SEARCH, ["p2", "p3", "p4", "p5"]),
        ("construction incl. initial region (8 / p1)", ["8"], ["p1"]),
        ("bookkeeping and other (7 / p7)", ["7"], ["p7"]),
    ]
    return [(lab, S(m, a, "ms"), S(q, b, "ms"), S(m, a, "ins"), S(q, b, "ins")) for lab, a, b in parts]


def gap_comb(p):
    m, c = T[p]["mplcp"], T[p]["comb"]
    parts = [
        ("region builds, failed included (6a, 6b, 5a / c5, c6)", ["6a", "6b"] + M_FAIL, ["c5", "c6"]),
        ("search against enumeration and feasibility (1 to 4, 5b / c1 to c4)", M_SEARCH, ["c1", "c2", "c3", "c4"]),
        ("construction incl. initial region (8 / c0)", ["8"], ["c0"]),
        ("bookkeeping and other (7 / c7, c8)", ["7"], ["c7", "c8"]),
    ]
    return [(lab, S(m, a, "ms"), S(c, b, "ms"), S(m, a, "ins"), S(c, b, "ins")) for lab, a, b in parts]


out = []
out.append("## Setup of the runs\n")
out.append("| problem | regions (mplcp / pd / comb) | mplcp ms | pd ms | comb ms | mplcp / pd | mplcp / comb | A/A | overhead of the counters (mplcp / pd / comb) | reps | kept reps (m, p, c), rejected | node, cpu, load |")
out.append("|---|---|---:|---:|---:|---:|---:|---:|---|---:|---|---|")
for p in ORDER:
    d = T[p]["d"]
    rj = d["rejected"]
    out.append(f"| {p} | {d['regions']['mplcp']} / {d['regions']['pd']} / {d['regions']['comb']} | {d['plain']['mplcp']:.2f} | {d['plain']['pd']:.2f} | {d['plain']['comb']:.2f} | {d['ratios']['M_over_P']:.3f} | {d['ratios']['M_over_C']:.3f} | {d['aa']:.3f} | {d['ov']['mplcp']:.3f} / {d['ov']['pd']:.3f} / {d['ov']['comb']:.3f} | {d['reps']} | {d['kept']['degM'][0]}, {d['kept']['degP'][0]}, {d['kept']['degC'][0]}; rejected {sum(rj['degM'])}, {sum(rj['degP'])}, {sum(rj['degC'])}; glitched intervals {d['glitches']['degM']}, {d['glitches']['degP']}, {d['glitches']['degC']} | {','.join(d['nodes'])}, {','.join(d['cpus'])}, {min(d['load'])}-{max(d['load'])} |")
out.append("\n## Per problem: mplcp by class, parametric_daqp and combinatorial by phase\n")
for p in ORDER:
    d = T[p]["d"]
    out.append(f"### {p} ({d['regions']['mplcp']} regions; mplcp {d['plain']['mplcp']:.2f} ms, parametric_daqp {d['plain']['pd']:.2f} ms, combinatorial {d['plain']['comb']:.2f} ms uninstrumented)\n")
    out.append(f"mplcp, {T[p]['mi'] / 1e3:.0f} kinstr per solve:\n")
    out.append(table(T[p]["mplcp"]))
    out.append(f"\nparametric_daqp, {T[p]['pi'] / 1e3:.0f} kinstr per solve:\n")
    out.append(table(T[p]["pd"]))
    out.append(f"\ncombinatorial, {T[p]['ci'] / 1e3:.0f} kinstr per solve:\n")
    out.append(table(T[p]["comb"]))
    out.append("")

out.append("## Near-degenerate part of mplcp: failed builds by reason, retries, certificate, thin builds\n")
out.append("Failed builds are the builds of candidates that ended without a region (their first attempt and retry included); the retry time is inside the class of the final outcome. `retries` are the second builds (law from the active set) after a Thin or Undecided first attempt; `cert fired` counts builds the facet-pair certificate refused without the Chebyshev LPs. The Farkas certificates sit inside the LPs and are not timed separately.\n")
out.append("| problem | Empty (n, ms) | Singular | Thin | Undecided | other | all failed, % of solve | retries (n, ms, % of solve) | cert fired | thin successful builds (n, ms, % of solve) | thin share of region builds |")
out.append("|---|---|---|---|---|---|---:|---|---:|---|---:|")
for p in ORDER:
    m = {r["id"]: r for r in T[p]["mplcp"]}
    ex = T[p]["d"]["mex"]
    tot = T[p]["d"]["plain"]["mplcp"]
    c = lambda i: f"{m[i]['n']:.0f}, {m[i]['ms']:.3f}"
    fail_ms = S(T[p]["mplcp"], M_FAIL, "ms")
    ret = ex["retry"]
    rt = ret[1] / ex["total"][0] * tot
    cert = ex["bgroups"]["built"]["subs"]["cert_fired"][0] + ex["bgroups"]["failed"]["subs"]["cert_fired"][0]
    thin_n = m["6a"]["n"]
    out.append(f"| {p} | {c('5a-empty')} | {c('5a-singular')} | {c('5a-thin')} | {c('5a-undecided')} | {c('5a-other')} | {100 * fail_ms / tot:.1f} | {ret[0]:.0f}, {rt:.3f}, {100 * rt / tot:.1f} | {cert:.0f} | {thin_n:.0f}, {m['6a']['ms']:.3f}, {100 * m['6a']['ms'] / tot:.1f} | {100 * thin_n / (thin_n + m['6b']['n']):.1f}% |")

out.append("\n### Where a build's time goes (sub-phases inside the builds, by outcome)\n")
out.append("Sub-phases of `build_region`: law and KKT rows, start LP (no hint only), facet-pair certificate bound, warm Chebyshev LP, cold Chebyshev LP (the re-solve after a warm LP that failed or gave a radius below 1e-8), and the rest (clip, box chain, row LPs, region assembly, margin checks). Times in ms per solve after the same scaling as the class tables.\n")
out.append("| problem | outcome | builds | build ms | law+KKT | start LP | cert bound | warm Chebyshev | cold Chebyshev (n, ms) | rest | cold per build, ms |")
out.append("|---|---|---:|---:|---:|---:|---:|---:|---|---:|---:|")
for p in ORDER:
    ex = T[p]["d"]["mex"]
    sc = T[p]["d"]["plain"]["mplcp"] / ex["total"][0]
    for g in ("built", "failed"):
        G = ex["bgroups"][g]
        tot = G["total"]
        s = G["subs"]
        ms = lambda x: x[1] * sc
        rest = tot[1] - sum(s[k][1] for k in ("law_kkt", "start_lp", "cert_bound", "warm_cheb", "cold_cheb"))
        cold = s["cold_cheb"]
        out.append(f"| {p} | {g} | {tot[0]:.0f} | {ms(tot):.3f} | {ms(s['law_kkt']):.3f} | {ms(s['start_lp']):.3f} | {ms(s['cert_bound']):.3f} | {ms(s['warm_cheb']):.3f} | {cold[0]:.0f}, {ms(cold):.3f} | {rest * sc:.3f} | {(ms(cold) / tot[0] if tot[0] else float('nan')):.4f} |")

out.append("\n## Zero-pivot facets by the type of the region they sit in (saturated: |A| >= n_x)\n")
out.append("Facet counts and the cost of classes 3a (scan, dependency, signs), 3b (member lookups) and 3c (member tests) in saturated and in other expanded regions; ms after the class scaling.\n")
out.append("| problem | region type | regions | expand ms (all facets) | zero-pivot facets | 3a ms | 3b ms | 3c ms | zero-pivot ms | zero-pivot % of solve | zero-pivot facets per region | zero-pivot us per facet |")
out.append("|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|")
for p in ORDER:
    ex = T[p]["d"]["mex"]
    tot = T[p]["d"]["plain"]["mplcp"]
    sc = tot / ex["total"][0]
    for k, tag in ((1, "sat"), (0, "non")):
        z = ex["zsat"][tag]
        rg = ex["regions_sat"][k]
        a, b, c1, c2 = z["3a"], z["3b"], z["3c-found"], z["3c-empty"]
        zms = (a[1] + b[1] + c1[1] + c2[1]) * sc
        nf = a[0]
        out.append(f"| {p} | {'saturated' if tag == 'sat' else 'not saturated'} | {rg[0]:.0f} | {rg[1] * sc:.3f} | {nf:.0f} | {a[1] * sc:.3f} | {b[1] * sc:.3f} | {(c1[1] + c2[1]) * sc:.3f} | {zms:.3f} | {100 * zms / tot:.1f} | {nf / rg[0] if rg[0] else float('nan'):.2f} | {1000 * zms / nf if nf else float('nan'):.3f} |")

out.append("\n## Gap decomposition against parametric_daqp (mplcp minus pd, per solve)\n")
out.append("| problem | part | mplcp ms | pd ms | diff ms | mplcp kinstr | pd kinstr | diff kinstr |")
out.append("|---|---|---:|---:|---:|---:|---:|---:|")
for p in ORDER:
    tm, tq = T[p]["d"]["plain"]["mplcp"], T[p]["d"]["plain"]["pd"]
    for lab, a, b, ai, bi in gap_pd(p):
        out.append(f"| {p} | {lab} | {a:.3f} | {b:.3f} | {a - b:+.3f} | {ai / 1e3:.0f} | {bi / 1e3:.0f} | {(ai - bi) / 1e3:+.0f} |")
    out.append(f"| {p} | **total** | {tm:.3f} | {tq:.3f} | {tm - tq:+.3f} | {T[p]['mi'] / 1e3:.0f} | {T[p]['pi'] / 1e3:.0f} | {(T[p]['mi'] - T[p]['pi']) / 1e3:+.0f} |")
out.append("\n## Gap decomposition against combinatorial (mplcp minus comb, per solve)\n")
out.append("| problem | part | mplcp ms | comb ms | diff ms | mplcp kinstr | comb kinstr | diff kinstr |")
out.append("|---|---|---:|---:|---:|---:|---:|---:|")
for p in ORDER:
    tm, tc = T[p]["d"]["plain"]["mplcp"], T[p]["d"]["plain"]["comb"]
    for lab, a, b, ai, bi in gap_comb(p):
        out.append(f"| {p} | {lab} | {a:.3f} | {b:.3f} | {a - b:+.3f} | {ai / 1e3:.0f} | {bi / 1e3:.0f} | {(ai - bi) / 1e3:+.0f} |")
    out.append(f"| {p} | **total** | {tm:.3f} | {tc:.3f} | {tm - tc:+.3f} | {T[p]['mi'] / 1e3:.0f} | {T[p]['ci'] / 1e3:.0f} | {(T[p]['mi'] - T[p]['ci']) / 1e3:+.0f} |")

out.append("\n## Missed regions: mplcp's regions against parametric_daqp's (alternation 0, one logged solve each, sets compared by their sorted active sets)\n")
out.append("| problem | mplcp regions | pd regions | both | only mplcp | of those thin (< 1e-6) | radius range of the missed | only pd | mplcp ms on missed (build + expand) | % of solve | thin missed ms | failed builds (n, ms) |")
out.append("|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---:|---|")
for p in ORDER:
    ms_ = T[p]["d"].get("miss")
    if not ms_:
        continue
    tot = T[p]["d"]["plain"]["mplcp"]
    out.append(f"| {p} | {ms_['mplcp_regions']} | {ms_['pd_regions']} | {ms_['both']} | {ms_['only_mplcp']} | {ms_['only_mplcp_thin']} | {ms_['only_mplcp_radius_min']:.1e} to {ms_['only_mplcp_radius_max']:.1e} | {ms_['only_pd']} | {ms_['only_mplcp_ms']:.3f} | {100 * ms_['only_mplcp_ms'] / tot:.2f} | {ms_['only_mplcp_thin_ms']:.3f} | {ms_['failed_builds']}, {ms_['failed_ms']:.3f} |")
out.append("\n## Successful builds by Chebyshev radius (alternation 0, logged solve; ms scaled to the uninstrumented time; expand = facet loop of the region)\n")
out.append("| problem | radius | regions | of them also in pd | build us/region | build kinstr/region | expand us/region | build ms (total) | % of solve |")
out.append("|---|---|---:|---:|---:|---:|---:|---:|---:|")
for p in ORDER:
    ms_ = T[p]["d"].get("miss")
    if not ms_:
        continue
    tot = T[p]["d"]["plain"]["mplcp"]
    for b in ms_["bins"]:
        if b["n"]:
            out.append(f"| {p} | {b['bin']} | {b['n']} | {b['in_pd']} | {1000 * b['build_ms'] / b['n']:.0f} | {b['build_ins'] / b['n'] / 1e3:.1f} | {1000 * b['expand_ms'] / b['n']:.0f} | {b['build_ms']:.2f} | {100 * b['build_ms'] / tot:.1f} |")
out.append("\n## Cost per region (ms and kinstr per region; mplcp and pd from the logged solves of alternation 0, scaled to the uninstrumented time)\n")
out.append("mplcp's cost of a region is its successful build (retry included) plus the expansion of the region (facet loop and tableau resolve of the popped region); pd's is its whole queue iteration for that set (pop, test, build, neighbour pushes). The failed builds of mplcp and pd's empty and LICQ tests belong to no region and are shown as the remainder.\n")
out.append("| problem | solver | regions | all-in ms/region (solve / regions) | all-in kinstr/region | region cost on regions both find, ms | on regions only mplcp finds (ms/region, kinstr/region) | on thin regions both find |")
out.append("|---|---|---:|---:|---:|---|---|---|")
for p in ORDER:
    d = T[p]["d"]
    ms_ = d.get("miss")
    for sv, key, ik, nk in (("mplcp", "mplcp", "mi", "mplcp"), ("parametric_daqp", "pd", "pi", "pd"), ("combinatorial", "comb", "ci", "comb")):
        n = d["regions"][nk]
        tot = d["plain"][key]
        ins = T[p][ik]
        line = f"| {p} | {sv} | {n} | {tot / n:.4f} | {ins / n / 1e3:.1f} |"
        if sv == "mplcp" and ms_:
            line += f" {ms_['both_ms_per_region']:.4f} ms, {ms_['both_ins_per_region'] / 1e3:.1f} kinstr | {ms_['only_mplcp_ms_per_region']:.4f} ms, {ms_['only_mplcp_ins_per_region'] / 1e3:.1f} kinstr | {ms_['thin_in_both_ms_per_region']:.4f} ms |"
        elif sv == "parametric_daqp" and ms_:
            sc = d["plain"]["pd"] / d["pex"]["total_ms_instr"]
            tsc = d["pex"]["tsc"]
            line += f" {ms_['pd_on_both_cyc'] / max(ms_['both'], 1) / tsc / 1e6 * sc:.4f} ms, {ms_['pd_on_both_ins'] / max(ms_['both'], 1) / 1e3:.1f} kinstr | missed | - |"
        else:
            line += " - | - | - |"
        out.append(line)

out.append("\n## Callgrind cross-check and per-function inclusive costs (masses3_N2, masses4_N2, masses5_N2; 5 solves per run)\n")
for p in ORDER:
    for tag, name in (("M", "mplcp"), ("P", "parametric_daqp"), ("C", "combinatorial")):
        c = CG.get(p, {}).get(tag, {})
        if not c:
            continue
        top = sorted(c.items(), key=lambda kv: -kv[1])
        top = [(k, v) for k, v in top if "rpopt" in k][:14]
        out.append(f"**{p}, {name}** (inclusive kinstr per solve; instrumented counter total {T[p][{'M': 'mi', 'P': 'pi', 'C': 'ci'}[tag]] / 1e3:.0f})\n")
        out.append("| function | kinstr per solve | % of the top entry |")
        out.append("|---|---:|---:|")
        for k, v in top:
            out.append(f"| `{k.replace('rpopt::', '')}` | {v / 5 / 1e3:.0f} | {100 * v / top[0][1]:.1f} |")
        out.append("")

REAL = {"thin": 0.5, "failed": 0.3, "cold": 0.7, "sat": 0.6, "empty": 0.5}


def levers(p):
    d = T[p]["d"]
    tot = d["plain"]["mplcp"]
    m = {r["id"]: r for r in T[p]["mplcp"]}
    ex = d["mex"]
    sc = tot / ex["total"][0]
    ms_ = d.get("miss")
    out = {}
    if ms_:
        b = {x["bin"]: x for x in ms_["bins"]}
        ref = b.get("1e-4 to 1e-2")
        th = b.get("1e-8 to 1e-6")
        if ref and ref["n"] and th and th["n"]:
            out["thin"] = th["n"] * (th["build_ms"] / th["n"] - ref["build_ms"] / ref["n"])
    fg = ex["bgroups"]["failed"]
    out["cold"] = fg["subs"]["cold_cheb"][1] * sc
    out["failed"] = (fg["total"][1] - fg["subs"]["cold_cheb"][1]) * sc
    zs = ex["zsat"]["sat"]
    out["sat"] = zs["3a"][1] * sc
    out["empty"] = m["3c-empty"]["ms"]
    return out


out.append("\n## Ranked levers (ms per solve and % of the mplcp solve)\n")
out.append("Each lever is tied to a measured class. `upper` is the whole measured cost the lever attacks (a bound, not a promise); `estimate` is upper times the factor in the last column, which is a judgement (what a first implementation could plausibly remove), not a measurement. Thin premium: thin successful builds (radius 1e-8 to 1e-6) cost more than builds of regions of radius 1e-4 to 1e-2; the upper bound is the excess over that reference.\n")
LV = [("thin", "L1 cheaper build of thin regions (class 6a: premium over a normal build)", REAL["thin"]), ("cold", "L2 skip the cold Chebyshev re-solve in failed builds (5a, sub-phase cold)", REAL["cold"]), ("sat", "L3 satpath: scan elision for zero-pivot facets of saturated regions (3a, saturated)", REAL["sat"]), ("empty", "L4 cheaper or skipped member tests that end empty (3c-empty)", REAL["empty"]), ("failed", "L5 cheaper rejection of failed builds apart from the cold LP (law, warm LP, certificate, rest of 5a)", REAL["failed"])]
heads = ["masses4_N2", "masses5_N2", "masses3_N4", "masses4_N3", "masses5_N3", "masses4_N4"]
out.append("| lever | " + " | ".join(f"{h} upper ms (%)" for h in heads) + " | factor | estimate on masses5_N3 / masses4_N4, ms (%) |")
out.append("|---|" + "---:|" * len(heads) + "---:|---|")
for k, lab, fac in LV:
    cells = []
    for h in heads:
        v = levers(h).get(k)
        tt = T[h]["d"]["plain"]["mplcp"]
        cells.append("-" if v is None else f"{v:.1f} ({100 * v / tt:.1f})")
    e = []
    for h in ("masses5_N3", "masses4_N4"):
        v = levers(h).get(k)
        tt = T[h]["d"]["plain"]["mplcp"]
        e.append("-" if v is None else f"{v * fac:.0f} ({100 * v * fac / tt:.1f})")
    out.append(f"| {lab} | " + " | ".join(cells) + f" | {fac} | {e[0]} / {e[1]} |")

open(sys.argv[2], "w").write("\n".join(out) + "\n")
