#!/usr/bin/env python3
"""Analysis of the profile-doc runs. Usage: analyze.py <data dir with hw/, alloc/, cg/> <results dir> <tex dir>
Reads the task outputs of hw.sbatch, alloc.sbatch and cg.sbatch (and the degeneracy profile's degen_tables.json for per-facet items) and writes
  <results>/mplcp_profile_doc.json   all numbers
  <results>/mplcp_profile_doc_*.csv  flat tables
  <tex>/tab_*.tex                    tables for mplcp_profile.tex
  <tex>/fig_areas_*.pdf            stacked bars by code area
"""
import glob, json, os, re, statistics, sys
from collections import Counter, defaultdict

FIGS_ONLY = len(sys.argv) == 4 and sys.argv[1] == "--figs"  # --figs <mplcp_profile_doc.json> <tex dir>: redraw the area figures from saved numbers
D, RES, TEX = ("", "", sys.argv[3]) if FIGS_ONLY else (sys.argv[1], sys.argv[2], sys.argv[3])
med = statistics.median
POPS = ["pop_014", "pop_009", "pop_059", "pop_021", "pop_010", "pop_081"]
MASSES = ["masses3_N2", "masses4_N2", "masses5_N2", "masses6_N2", "masses4_N3", "masses5_N3", "masses4_N4"]
MIDS = ["pop_097", "rand_t8_x5_m20_s1"]  # mid-band problems where mplcp wins only modestly (goal status 6: 0.957, 0.857)
ALL = POPS + MASSES + MIDS
EXTRA = {"pop_097": "combinatorial_graph", "rand_t8_x5_m20_s1": "combinatorial_graph", "pop_059": "combinatorial_graph", "pop_021": "combinatorial_graph", "pop_010": "combinatorial_graph", **{m: "combinatorial" for m in MASSES}}
SHORT = {"mplcp": "mplcp", "parametric_daqp": "pdaqp", "combinatorial": "comb", "combinatorial_graph": "comb_graph"}
GS6 = {  # goal status 6 solve ratio against the best other solver (2), and that solver
    "pop_014": (1.215, "parametric_daqp"), "pop_081": (1.206, "parametric_daqp"), "pop_059": (1.152, "parametric_daqp"), "pop_009": (1.116, "parametric_daqp"),
    "pop_021": (1.106, "combinatorial_graph"), "pop_010": (1.021, "combinatorial_graph"),
    "masses3_N2": (0.923, "graph"), "masses4_N2": (0.901, "combinatorial"), "masses4_N3": (0.964, "combinatorial"), "masses4_N4": (0.846, "combinatorial"),
    "masses5_N3": (0.989, "combinatorial"), "pop_097": (0.957, "parametric_daqp"), "rand_t8_x5_m20_s1": (0.857, "combinatorial_graph"),
}
tx = lambda s: s.replace("_", r"\_")

# ---------------------------------------------------------------- hardware counters
def load_hw(prob):
    runs = []
    for f in sorted(glob.glob(f"{D}/hw/{prob}.*.txt")):
        r = {"file": f}
        for line in open(f):
            t = line.rstrip("\n").split("\t")
            if t[0] in ("M", "M2", "P", "X"):
                r[t[0]] = json.loads(t[1])
            elif t[0] == "node":
                r["node"], r["cpu"], r["load0"] = t[1], t[3], float(t[5])
            elif t[0] == "load1":
                r["load1"] = float(t[1])
            elif t[0] == "reps":
                r["reps"] = int(t[1])
        if "M" in r:
            runs.append(r)
    return runs


def hw_metrics(j):
    """per-solve numbers of one hw_profile run"""
    reps = j["reps"]
    out = {"regions": j["regions"], "reps": reps}
    A, B, C = j.get("A", {}), j.get("B", {}), j.get("C", {})
    out["mux"] = max((g["enabled_ns"] / g["running_ns"] if g.get("running_ns") else float("nan")) for g in (A, B, C) if "enabled_ns" in g) if any("enabled_ns" in g for g in (A, B, C)) else float("nan")
    for tag, g in (("A", A), ("B", B), ("C", C)):
        if "cycles" in g:
            out["cyc" + tag] = g["cycles"] / reps
            out["ins" + tag] = g["instructions"] / reps
            out["ms" + tag] = g["median_ms"]
    out["cyc"] = med([out[k] for k in ("cycA", "cycB", "cycC") if k in out])
    out["ins"] = med([out[k] for k in ("insA", "insB", "insC") if k in out])
    out["ms"] = med([out[k] for k in ("msA", "msB", "msC") if k in out])
    out["ipc"] = out["ins"] / out["cyc"]
    out["ghz"] = out["cyc"] / (out["ms"] * 1e6)
    if "branches" in A:
        out["br"] = A["branches"] / reps
        out["brmiss"] = A["branch_misses"] / reps
    if "l1d_accesses" in B:
        out["l1a"] = B["l1d_accesses"] / reps
        out["l1m"] = B["l1d_misses"] / reps
    if "cache_misses_hw" in C:
        out["llc"] = C["cache_misses_hw"] / reps
        out["dtlb"] = C["dtlb_misses"] / reps
    out["avail"] = {t: ("error" not in g) for t, g in (("A", A), ("B", B), ("C", C))}
    return out


def hw_summary():
    res = {}
    for p in ALL:
        runs = load_hw(p)
        if not runs:
            continue
        X = EXTRA.get(p)
        d = {"alts": len(runs), "nodes": sorted({r["node"] for r in runs}), "load": [round(r["load0"]) for r in runs]}
        tags = ["M", "M2", "P"] + (["X"] if any("X" in r for r in runs) else [])
        per = {t: [hw_metrics(r[t]) for r in runs if t in r] for t in tags}
        keys = ["cyc", "ins", "ms", "ipc", "ghz", "br", "brmiss", "l1a", "l1m", "llc", "dtlb", "regions", "mux"]
        for t in tags:
            d[t] = {k: med([x[k] for x in per[t] if k in x]) for k in keys if any(k in x for x in per[t])}
        # M is the mplcp of the first copy; the two copies are pooled for the table
        d["Mpool"] = {k: med([x[k] for x in per["M"] + per["M2"] if k in x]) for k in keys if any(k in x for x in per["M"])}
        # ratios inside the task (same node and moment), then the median over the tasks
        def ratio(a, b, k):
            return med([ra[k] / rb[k] for ra, rb in zip(per[a], per[b]) if k in ra and k in rb])
        d["AA"] = {k: ratio("M", "M2", k) for k in ("cyc", "ins", "ms")}
        d["MP"] = {k: ratio("M", "P", k) for k in ("cyc", "ins", "ms", "ipc")}
        if "X" in tags:
            d["MX"] = {k: ratio("M", "X", k) for k in ("cyc", "ins", "ms", "ipc")}
        d["algX"] = X
        d["spread_ms"] = [min(x["ms"] for x in per["M"]), max(x["ms"] for x in per["M"])]
        res[p] = d
    return res


# ---------------------------------------------------------------- allocation
def alloc_summary():
    res = {}
    for f in sorted(glob.glob(f"{D}/alloc/*.json")):
        j = json.load(open(f))
        res.setdefault(j["problem"], {})[j["alg"]] = j
    return res


# ---------------------------------------------------------------- callgrind
LINE = re.compile(r"^\s*([\d,]+) \(\s*[\d.]+%\)\s+(.*)$")
PFX = re.compile(r"^(?:(?:[^\s:]*[/.][^\s:]*|\?\?\?):)?(.*)$")


def cg_parse(path):
    d = Counter()
    tot = 0
    for line in open(path):
        m = LINE.match(line)
        if not m:
            continue
        ir = int(m.group(1).replace(",", ""))
        rest = re.sub(r"\s+\[[^\]]*\]$", "", m.group(2))
        if rest.startswith("PROGRAM TOTALS"):
            tot = ir
            continue
        name = PFX.match(rest).group(1)
        d[name] += ir
    return d, tot


# ordered rules, first match wins: (area, regex on the function name)
AREAS = [
    ("alloc", "allocation (malloc, free, Vec growth)"),
    ("copy", "memory copy and set"),
    ("hash", "hashing and Seen"),
    ("lp", "LP engine (revised simplex)"),
    ("daqp", "DAQP"),
    ("box", "region build: box chain"),
    ("rb", "region build: redundancy, Chebyshev, law"),
    ("search", "neighbour search (scan, rank-1, members, candidates)"),
    ("linalg", "linear algebra kernels"),
    ("setup", "setup, queue and bookkeeping"),
    ("other", "other"),
]
RULES = [
    ("alloc", r"^(_int_malloc|_int_free|malloc|free|calloc|realloc|_int_realloc|_int_memalign|malloc_consolidate|cfree|__libc_|alloc::|<alloc::|__rust_|__rdl_|_int_|unlink_chunk|sysmalloc|munmap|brk|mmap|std::alloc|core::ptr::drop_in_place<alloc::vec|core::ptr::drop_in_place<rpopt::linalg::Mat)"),
    ("copy", r"^(__memcpy|__memset|__memmove|memcpy|memset|memmove|__mem|__strlen|__bzero|_dl_)"),
    ("hash", r"hashbrown|siphash|Hasher|std::collections|seen_claim|Seen|fxhash|<core::hash"),
    ("lp", r"solver::lp|lp_core|lp_rev|lp_small|lp_flags|rev::|LocalKey"),
    ("daqp", r"pdaqp::daqp"),
    ("box", r"boxlp::|propagate_box|engine_bound|box_chain|fill_r"),
    ("rb", r"mplcp::build::|mplcp_build|gen_cr_from_kkt|kkt_region|clip_flags|chebyshev|unique_hyperplane|remove_duplicate|region_rows|xtheta|certificate|law_|build_region|region_from"),
    ("search", r"algorithms::mplcp::"),  # every remaining mplcp helper (idx_settled, ACache::ensure, daqp_certainly_empty, lex_lemke, tableau_for_gram, build_cand self)
    ("search", r"mplcp::(adjacent|rank1|null_basis|expand_candidates|pivot|Tab|Basis|scan|first_|index_first|walk|pop|solve|initial)|<rpopt::algorithms::mplcp::Tab|pivot_facet|pdaqp::pdaqp|pdaqp::(candidates|count|licq|gram)|rank1"),
    ("linalg", r"linalg::|nalgebra|matrixmultiply|gemm|Lu::|Mat::"),
    ("setup", r"MpProgram|serde|dedupe|Plcp|Presolve|presolve|from_json|Solution|unreduce|relabel|VecDeque|BinaryHeap|std::|core::|rpopt::"),
]
RULES = [(a, re.compile(r)) for a, r in RULES]


def area_of(name):
    for a, r in RULES:
        if r.search(name):
            return a
    return "other"


def cg_all():
    res = {}
    for p in ALL:
        for alg in ("mplcp", "parametric_daqp", "combinatorial", "combinatorial_graph"):
            f = f"{D}/cg/{p}.{alg}.self.txt"
            if not os.path.exists(f):
                continue
            n = int(open(f"{D}/cg/{p}.{alg}.nsolves").read())
            slf, tot = cg_parse(f)
            inc, tot2 = cg_parse(f"{D}/cg/{p}.{alg}.incl.txt")
            areas = Counter()
            for k, v in slf.items():
                areas[area_of(k)] += v
            res.setdefault(p, {})[alg] = {"n": n, "total": tot / n, "areas": {a: v / n for a, v in areas.items()},
                                          "top_self": [(k, v / n) for k, v in slf.most_common(25)], "top_incl": [(k, v / n) for k, v in inc.most_common(25)],
                                          "other_names": [(k, v / n) for k, v in slf.most_common() if area_of(k) == "other"][:15],
                                          "all_self": {k: v / n for k, v in slf.items()}, "incl": {k: v / n for k, v in inc.items()}}
    return res


# ---------------------------------------------------------------- output
def num(x, nd=3):
    """compact number: nd significant digits, thin-space thousands"""
    if x is None or x != x:
        return "--"
    if x == 0:
        return "0"
    from math import floor, log10
    d = max(0, nd - 1 - int(floor(log10(abs(x)))))
    s = f"{x:,.{d}f}"
    return s.replace(",", "\\,")


COL = {"box": "#41ab5d", "rb": "#a1d99b", "lp": "#4292c6", "daqp": "#e7298a", "search": "#fd8d3c", "hash": "#8c6bb1", "setup": "#c9c9c9",
       "alloc": "#cb181d", "copy": "#fdae6b", "linalg": "#6baed6", "other": "#636363"}
ORDER = ["box", "rb", "lp", "daqp", "search", "linalg", "hash", "alloc", "copy", "setup", "other"]
LAB = dict(AREAS)


def write_areas(cg):
    """two figures, three panels per row, fonts sized for print at the text width: fig_areas_pop.pdf (the six POP instances) and fig_areas_big.pdf (masses and mid-band)"""
    import matplotlib
    matplotlib.use("Agg")
    import matplotlib.pyplot as plt
    from matplotlib.patches import Patch
    sets = [("fig_areas_pop.pdf", [p for p in POPS if p in cg]), ("fig_areas_big.pdf", [p for p in MASSES + MIDS if p in cg])]
    for fn, insts in sets:
        ncol = 3
        nrow = (len(insts) + ncol - 1) // ncol
        fig, axs = plt.subplots(nrow, ncol, figsize=(8.4, 2.35 * nrow + 1.5))
        axs = axs.flatten()
        for ax, p in zip(axs, insts):
            algs = [a for a in ("mplcp", "parametric_daqp", EXTRA.get(p)) if a and a in cg[p]]
            for xi, a in enumerate(algs):
                bot = 0
                for ar in ORDER:
                    v = cg[p][a]["areas"].get(ar, 0) / 1e6
                    ax.bar(xi, v, bottom=bot, color=COL[ar], width=0.7, edgecolor="white", linewidth=0.3)
                    bot += v
                ax.text(xi, bot, num(bot, 3).replace("\\,", ""), ha="center", va="bottom", fontsize=9)
            ax.set_xticks(range(len(algs)))
            ax.set_xticklabels([SHORT[a] for a in algs], fontsize=9)
            ax.set_title(p.replace("_", "\u200a_"), fontsize=11)
            ax.tick_params(axis="y", labelsize=9)
            ax.set_ylabel("Minstr per solve", fontsize=9)
            ax.set_ylim(0, ax.get_ylim()[1] * 1.15)
            for sp in ("top", "right"):
                ax.spines[sp].set_visible(False)
        for ax in axs[len(insts):]:
            ax.axis("off")
        fig.legend(handles=[Patch(color=COL[a], label=LAB[a]) for a in ORDER], loc="lower center", ncol=2, fontsize=8.5, frameon=False)
        fig.tight_layout(rect=(0, 1.45 / (2.35 * nrow + 1.5), 1, 1))
        fig.savefig(f"{TEX}/{fn}")


def area_table(cg, insts, algs_of, name):
    """rows: areas; for every instance one column per solver (Minstr per solve)"""
    cols = [(p, a) for p in insts if p in cg for a in algs_of(p) if a in cg[p]]
    spec = "@{\\extracolsep{\\fill}}p{4.3cm}" + "r" * len(cols) + "@{}"
    head1 = " & ".join([""] + [f"\\multicolumn{{{sum(1 for c in cols if c[0] == p)}}}{{c}}{{\\texttt{{{tx(p)}}}}}" for p in insts if any(c[0] == p for c in cols)]) + " \\\\"
    head2 = " & ".join([""] + [tx(SHORT[a]) for _, a in cols]) + " \\\\"
    rules, n0 = [], 2
    for p in insts:
        k = sum(1 for c in cols if c[0] == p)
        if k:
            rules.append(f"\\cmidrule(lr){{{n0}-{n0 + k - 1}}}")
            n0 += k
    lines = [f"\\begin{{tabular*}}{{\\textwidth}}{{{spec}}}", "\\toprule", head1, "".join(rules), head2, "\\midrule"]
    for ar in ORDER:
        row = [LAB[ar]] + [num(cg[p][a]["areas"].get(ar, 0) / 1e6) for p, a in cols]
        lines.append(" & ".join(row) + " \\\\")
    lines.append("\\midrule")
    lines.append(" & ".join(["total"] + [num(cg[p][a]["total"] / 1e6) for p, a in cols]) + " \\\\")
    lines.append("\\bottomrule\n\\end{tabular*}")
    open(f"{TEX}/{name}", "w").write("\n".join(lines) + "\n")


def top_table(cg, p, name, k=8):
    algs = [a for a in ("mplcp", "parametric_daqp", EXTRA.get(p)) if a and a in cg[p]]
    lines = ["\\begin{tabular}{@{}" + "p{3.9cm}r" * len(algs) + "@{}}", "\\toprule", " & ".join(f"\\multicolumn{{2}}{{c}}{{{tx(SHORT[a])}}}" for a in algs) + " \\\\",
             " & ".join("function & \\% " for a in algs) + " \\\\", "\\midrule"]
    for i in range(k):
        cells = []
        for a in algs:
            nm, v = cg[p][a]["top_self"][i]
            nm = nm.replace("rpopt::", "").replace("algorithms::", "")
            nm = tx(nm).replace("::", "::\\allowbreak{}").replace("\\_", "\\_\\allowbreak{}")
            cells += [f"{{\\scriptsize\\raggedright\\texttt{{{nm}}}\\par}}", f"{100 * v / cg[p][a]['total']:.1f}"]
        lines.append(" & ".join(cells) + " \\\\")
    lines.append("\\bottomrule\n\\end{tabular}")
    open(f"{TEX}/{name}", "w").write("\n".join(lines) + "\n")


def write_csv_cg(cg):
    L = ["instance,solver,kind,rank,function,Ir_per_solve,pct_of_solve"]
    for p, x in cg.items():
        for a, d in x.items():
            for kind, key in (("self", "top_self"), ("inclusive", "top_incl")):
                for i, (k, v) in enumerate(d[key]):
                    L.append(f'{p},{a},{kind},{i + 1},"{k}",{v:.0f},{100 * v / d["total"]:.2f}')
            for ar in ORDER:
                L.append(f'{p},{a},area,,"{LAB[ar]}",{d["areas"].get(ar, 0):.0f},{100 * d["areas"].get(ar, 0) / d["total"]:.2f}')
            L.append(f'{p},{a},total,,"all",{d["total"]:.0f},100')
    open(f"{RES}/mplcp_profile_doc_callgrind.csv", "w").write("\n".join(L) + "\n")


def hw_tables(hw):
    """hardware counter tables (POP instances; masses and mid-band): one block per instance, solver rows and the mplcp/other ratio rows"""
    for name, insts in (("tab_hw_pop.tex", POPS), ("tab_hw_big.tex", MASSES + MIDS)):
        lines = ["\\begin{tabular}{@{}llrrrrrrrr@{}}", "\\toprule",
                 "instance & solver & ms & Mcycles & Minstr & IPC & br.\\ miss & L1d miss & cache miss & dTLB miss \\\\",
                 " & & & & & & \\multicolumn{4}{c}{per 1000 instructions} \\\\", "\\midrule"]
        for p in insts:
            if p not in hw:
                continue
            d = hw[p]
            first = True
            for tag, alg in (("Mpool", "mplcp"), ("P", "parametric_daqp"), ("X", d.get("algX"))):
                if tag not in d:
                    continue
                m = d[tag]
                k = lambda key: (1000 * m[key] / m["ins"]) if key in m else None
                lines.append(" & ".join([f"\\texttt{{{tx(p)}}}" if first else "", tx(SHORT[alg]), num(m["ms"]), num(m["cyc"] / 1e6), num(m["ins"] / 1e6), f"{m['ipc']:.2f}",
                                         num(k("brmiss")), num(k("l1m")), num(k("llc")), num(k("dtlb"))]) + " \\\\")
                first = False
            r = d["MP"]
            lines.append(" & ".join(["", "mplcp / pdaqp", f"{r['ms']:.3f}", f"{r['cyc']:.3f}", f"{r['ins']:.3f}", f"{r['ipc']:.3f}", "", "", "", ""]) + " \\\\")
            if "MX" in d:
                r = d["MX"]
                lines.append(" & ".join(["", f"mplcp / {tx(SHORT[d[chr(97)+'lgX']])}", f"{r['ms']:.3f}", f"{r['cyc']:.3f}", f"{r['ins']:.3f}", f"{r['ipc']:.3f}", "", "", "", ""]) + " \\\\")
            lines.append("\\addlinespace")
        lines.append("\\bottomrule\n\\end{tabular}")
        open(f"{TEX}/{name}", "w").write("\n".join(lines) + "\n")


def alloc_table(al):
    lines = ["\\begin{tabular}{@{}llrrrrrrr@{}}", "\\toprule", "instance & solver & regions & allocations & per region & reallocs & MB requested & peak live MB & peak RSS MB \\\\", "\\midrule"]
    for p in ALL:
        if p not in al:
            continue
        first = True
        for alg in ("mplcp", "parametric_daqp", EXTRA.get(p)):
            if alg not in al[p]:
                continue
            j = al[p][alg]
            lines.append(" & ".join([f"\\texttt{{{tx(p)}}}" if first else "", tx(SHORT[alg]), f"{j['regions']:,}".replace(",", "\\,"), num(j["allocs"]), num(j["allocs"] / j["regions"]), num(j["reallocs"]),
                                     num(j["bytes"] / 1e6), num(j["peak_live_bytes"] / 1e6), num(j["vmhwm_kb_after"] / 1e3)]) + " \\\\")
            first = False
        lines.append("\\addlinespace")
    lines.append("\\bottomrule\n\\end{tabular}")
    open(f"{TEX}/tab_alloc.tex", "w").write("\n".join(lines) + "\n")


ALLOC = {}


BUILD_FN = {"mplcp": ["rpopt::algorithms::mplcp::build_cand", "rpopt::algorithms::mplcp::initial_region"]}
GEN = ["rpopt::mpqp_utils::gen_cr_from_kkt"]


def build_inclusive(d, alg):
    """instructions per solve inside the region build: mplcp build_cand (every build after the first, with its retry and checks) plus initial_region (the first region);
    the other solvers gen_cr_from_kkt. Inclusive callgrind counts."""
    names = BUILD_FN.get(alg, GEN)
    return sum(d["incl"].get(n, 0) for n in names)


def build_table(cg):
    L = ["\\begin{tabular}{@{}llrrrrrr@{}}", "\\toprule", "instance & solver & total Minstr & build Minstr & build \\% & rest Minstr & regions & build kinstr / region \\\\", "\\midrule"]
    rows = []
    for p in ALL:
        if p not in cg:
            continue
        first = True
        for alg in ("mplcp", "parametric_daqp", EXTRA.get(p)):
            if alg not in cg[p]:
                continue
            d = cg[p][alg]
            b = build_inclusive(d, alg)
            R = ALLOC.get(p, {}).get(alg, {}).get("regions")
            L.append(" & ".join([f"\\texttt{{{tx(p)}}}" if first else "", tx(SHORT[alg]), num(d["total"] / 1e6), num(b / 1e6), f"{100 * b / d['total']:.1f}", num((d["total"] - b) / 1e6),
                                 f"{R:,}".replace(",", "\\,") if R else "--", num(b / R / 1e3) if R else "--"]) + " \\\\")
            rows.append((p, alg, d["total"], b, R))
            first = False
        L.append("\\addlinespace")
    L.append("\\bottomrule\n\\end{tabular}")
    open(f"{TEX}/tab_build.tex", "w").write("\n".join(L) + "\n")
    return rows


def norm_tables(hw, cg):
    """per region (time, instructions) for every instance and solver; per facet and per candidate for the POP instances (items of the degeneracy profile)"""
    tj = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "results", "mplcp_degeneracy_profile_raw", "degen_tables.json")))["tables"]
    HEAD = ["\\begin{tabular}{@{}llrrrrr@{}}", "\\toprule", "instance & solver & regions & $\\mu$s / region & kinstr / region & facets or candidates & $\\mu$s / facet \\\\", "\\midrule"]
    L = list(HEAD)
    out = {}
    for p in ALL:
        if p == MASSES[0]:
            L.append("\\bottomrule\n\\end{tabular}")
            open(f"{TEX}/tab_norm_pop.tex", "w").write("\n".join(L) + "\n")
            L = list(HEAD)
        if p not in hw:
            continue
        first = True
        for tag, alg in (("Mpool", "mplcp"), ("P", "parametric_daqp"), ("X", hw[p].get("algX"))):
            if tag not in hw[p]:
                continue
            m = hw[p][tag]
            R = int(m["regions"])
            items = None
            if p in tj and alg in ("mplcp", "parametric_daqp"):
                rows = tj[p]["mplcp" if alg == "mplcp" else "pdaqp"]
                if alg == "mplcp":
                    items = sum(r["n"] for r in rows if r["id"] in ("1", "2a", "2b", "2c", "3a", "4"))
                else:
                    items = next(r["n"] for r in rows if r["id"] == "p2")
            out[(p, alg)] = {"us_region": m["ms"] * 1e3 / R, "kinstr_region": m["ins"] / R / 1e3, "items": items}
            L.append(" & ".join([f"\\texttt{{{tx(p)}}}" if first else "", tx(SHORT[alg]), f"{R:,}".replace(",", "\\,"), num(m["ms"] * 1e3 / R), num(m["ins"] / R / 1e3),
                                 f"{items:,.0f}".replace(",", "\\,") if items else "--", num(m["ms"] * 1e3 / items) if items else "--"]) + " \\\\")
            first = False
        L.append("\\addlinespace")
    L.append("\\bottomrule\n\\end{tabular}")
    open(f"{TEX}/tab_norm_big.tex", "w").write("\n".join(L) + "\n")
    return out


def extra_table(hw):
    """cost of the regions mplcp returns beyond the other solver's: proportional estimate (every region at the average cost of mplcp's own), and the ratio after removing it"""
    L = ["\\begin{tabular}{@{}llrrrrrrrr@{}}", "\\toprule", "instance & against & regions & extra & extra \\% & ratio now & no extras (est.) & at 0.5x & at 2x \\\\", "\\midrule"]
    out = {}
    for p in ALL:
        if p not in hw or p not in ALLOC:
            continue
        Rm = ALLOC[p].get("mplcp", {}).get("regions")
        first = True
        for tag, alg in (("P", "parametric_daqp"), ("X", hw[p].get("algX"))):
            if tag not in hw[p] or alg not in ALLOC[p]:
                continue
            Rw = ALLOC[p][alg]["regions"]
            dlt = Rm - Rw
            r = hw[p]["MP" if tag == "P" else "MX"]["ms"]
            share = dlt / Rm
            after = r * (1 - share) / 1.0
            after2 = r * (1 - 2 * share)
            out[(p, alg)] = {"extra": dlt, "share": share, "now": r, "after": after, "after2": after2, "afterh": r * (1 - 0.5 * share)}
            L.append(" & ".join([f"\\texttt{{{tx(p)}}}" if first else "", tx(SHORT[alg]), f"{Rm:,}".replace(",", "\\,"), f"{dlt:,}".replace(",", "\\,"), f"{100 * share:.1f}", f"{r:.3f}", f"{after:.3f}", f"{r * (1 - 0.5 * share):.3f}", f"{after2:.3f}"]) + " \\\\")
            first = False
        L.append("\\addlinespace")
    L.append("\\bottomrule\n\\end{tabular}")
    open(f"{TEX}/tab_extra.tex", "w").write("\n".join(L) + "\n")
    return out


def bound_table(cg, hw):
    """what bounds the speedup: instructions of mplcp / of the other solver, the same with mplcp's non-build work set to zero, the IPC ratio, and the time ratio"""
    L = ["\\begin{tabular}{@{}llrrrrrr@{}}", "\\toprule",
         "instance & against & Minstr ratio & build-only bound & other work & IPC ratio & time floor & time ratio \\\\", "\\midrule"]
    out = {}
    for p in ALL:
        if p not in cg or p not in hw:
            continue
        first = True
        for tag, alg in (("P", "parametric_daqp"), ("X", hw[p].get("algX"))):
            if alg is None or alg not in cg[p] or ("MP" if tag == "P" else "MX") not in hw[p]:
                continue
            m = cg[p]["mplcp"]
            w = cg[p][alg]
            bm = build_inclusive(m, "mplcp")
            r = hw[p]["MP" if tag == "P" else "MX"]
            out[(p, alg)] = {"ins": m["total"] / w["total"], "bound": bm / w["total"], "ipc": r["ipc"], "cyc": r["cyc"], "ms": r["ms"]}
            L.append(" & ".join([f"\\texttt{{{tx(p)}}}" if first else "", tx(SHORT[alg]), f"{m['total'] / w['total']:.3f}", f"{bm / w['total']:.3f}", f"{(m['total'] - bm) / w['total']:.3f}", f"{r['ipc']:.3f}", f"{bm / w['total'] / r['ipc']:.3f}", f"{r['ms']:.3f}"]) + " \\\\")
            first = False
        L.append("\\addlinespace")
    L.append("\\bottomrule\n\\end{tabular}")
    open(f"{TEX}/tab_bound.tex", "w").write("\n".join(L) + "\n")
    return out


def gap_table(cg):
    """instruction gap mplcp minus pdaqp, by group of areas (Minstr); build = box chain + redundancy/Chebyshev/law + LP engine"""
    L = ["\\begin{tabular}{@{}lrrrrrrr@{}}", "\\toprule", "instance & gap Minstr & gap \\% & build & DAQP & search & overhead & extra regions \\\\", "\\midrule"]
    out = {}
    for p in ALL:
        if p not in cg or "parametric_daqp" not in cg[p]:
            continue
        m, w = cg[p]["mplcp"], cg[p]["parametric_daqp"]
        dd = lambda ks: sum(m["areas"].get(k, 0) - w["areas"].get(k, 0) for k in ks) / 1e6
        gap = (m["total"] - w["total"]) / 1e6
        ext = ALLOC[p]["mplcp"]["regions"] - ALLOC[p]["parametric_daqp"]["regions"]
        row = [gap, 100 * gap * 1e6 / w["total"], dd(["box", "rb", "lp"]), dd(["daqp"]), dd(["search"]), dd(["alloc", "copy", "hash", "setup", "linalg", "other"]), ext]
        out[p] = row
        L.append(" & ".join([f"\\texttt{{{tx(p)}}}", num(row[0]), f"{row[1]:.1f}", num(row[2]), num(row[3]), num(row[4]), num(row[5]), f"{ext:,}".replace(",", "\\,")]) + " \\\\")
    L.append("\\bottomrule\n\\end{tabular}")
    open(f"{TEX}/tab_gap.tex", "w").write("\n".join(L) + "\n")
    return out


def main():
    hw = hw_summary()
    al = alloc_summary()
    ALLOC.update(al)
    cg = cg_all()
    os.makedirs(RES, exist_ok=True)
    json.dump({"hw": hw, "alloc": al, "cg": {p: {a: {k: v for k, v in d.items() if k not in ("all_self", "incl")} for a, d in x.items()} for p, x in cg.items()}}, open(f"{RES}/mplcp_profile_doc.json", "w"), indent=1)
    print("hw", list(hw), "alloc", list(al), "cg", list(cg))
    if cg:
        write_csv_cg(cg)
        write_areas(cg)
        win = lambda p: ["mplcp", "parametric_daqp"] + ([EXTRA[p]] if p in EXTRA and EXTRA[p] == "combinatorial_graph" else [])
        mm = lambda p: ["mplcp", "parametric_daqp", "combinatorial"]
        area_table(cg, ["pop_014", "pop_009", "pop_059"], win, "tab_areas_p1.tex")
        area_table(cg, ["pop_021", "pop_010", "pop_081"], win, "tab_areas_p2.tex")
        area_table(cg, ["masses3_N2", "masses4_N2", "masses5_N2"], mm, "tab_areas_m1.tex")
        area_table(cg, ["masses6_N2", "masses4_N3"], mm, "tab_areas_m2.tex")
        area_table(cg, MIDS, win, "tab_areas_mid.tex")
        for q in ("pop_014", "pop_021", "masses4_N3", "rand_t8_x5_m20_s1"):
            top_table(cg, q, f"tab_top_{q}.tex")
        for p in cg:
            for a, d in cg[p].items():
                print(p, a, "other names:", [(k[:40], round(v / d["total"] * 100, 1)) for k, v in d["other_names"][:4]])
    if cg:
        build_table(cg)
        gap_table(cg)
    if hw:
        hw_tables(hw)
        if cg:
            norm_tables(hw, cg)
        extra_table(hw)
        if cg:
            bound_table(cg, hw)
    if al:
        alloc_table(al)
    return hw, al, cg


if __name__ == "__main__":
    if FIGS_ONLY:
        write_areas(json.load(open(sys.argv[2]))["cg"])
    else:
        main()
