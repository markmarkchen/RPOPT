#!/usr/bin/env python3
"""All 64 problems of set.csv. Usage: analyze_all.py <raw dir> <out dir>
Reads hw/ (5 detailed problems, tags M M2 P X), hwall/ (59 problems, tags M M2 W), cg/ cgc/ (5 detailed), cgall_plain/ cgall_cache/ (callgrind), deg/ (degen_profile).
Writes <out>/all_problems.json and all_problems.csv, prints the tables used in mplcp_reprofile_gs7.md."""
import csv, glob, importlib.util, json, os, re, statistics, sys
from collections import Counter, defaultdict

RAW, OUT = sys.argv[1], sys.argv[2]
HERE = os.path.dirname(os.path.abspath(__file__))
med = statistics.median


def load_mod(name, path, argv):
    old = sys.argv
    sys.argv = argv
    spec = importlib.util.spec_from_file_location(name, path)
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    sys.argv = old
    return m


A = load_mod("analyze", f"{HERE}/analyze.py", ["analyze", RAW, "/dev/null"])
MP = load_mod("mp_analyze", f"{HERE}/../masses_profile/analyze.py", ["analyze", RAW, "/dev/null"])
PROBS = list(csv.DictReader(open(f"{HERE}/set.csv")))
DETAIL = {"pop_014": "P", "pop_021": "X", "pop_059": "P", "pop_009": "P", "pop_010": "P"}
SHORT = {"mplcp": "mplcp", "parametric_daqp": "pdaqp", "combinatorial_graph": "cgraph", "graph": "graph", "combinatorial": "comb", "geometric": "geom"}


# ------------------------------------------------------------------ hardware counters
def load_runs(p):
    runs = []
    if p in DETAIL:
        files, wtag = sorted(glob.glob(f"{RAW}/hw/{p}.*.txt")), DETAIL[p]
    else:
        files, wtag = sorted(glob.glob(f"{RAW}/hwall/{p}.*.txt")), "W"
    for f in files:
        r = {}
        for line in open(f):
            t = line.rstrip("\n").split("\t")
            if t[0] in ("M", "M2", "P", "X", "W"):
                r[t[0]] = json.loads(t[1])
            elif t[0] == "node":
                r["node"], r["load0"] = t[1], float(t[5])
        if "M" in r and wtag in r:
            r["Wtag"] = wtag
            runs.append(r)
    return runs


def hwm(j):
    n = j["reps"]
    A_, B_, C_ = j["A"], j["B"], j["C"]
    o = {"regions": j["regions"]}
    o["cyc"] = med([g["cycles"] / n for g in (A_, B_, C_)])
    o["ins"] = med([g["instructions"] / n for g in (A_, B_, C_)])
    o["ms"] = med([g["median_ms"] for g in (A_, B_, C_)])
    o["brmiss"], o["l1m"], o["llc"] = A_["branch_misses"] / n, B_["l1d_misses"] / n, C_["cache_misses_hw"] / n
    o["ipc"] = o["ins"] / o["cyc"]
    return o


def hw_problem(p):
    runs = load_runs(p)
    if not runs:
        return None
    ms_, ws_ = [hwm(r["M"]) for r in runs], [hwm(r[r["Wtag"]]) for r in runs]
    d = {"alts": len(runs), "nodes": [r["node"] for r in runs], "loads": [r["load0"] for r in runs]}
    for k in ("cyc", "ins", "ipc", "ms"):
        rs = [m[k] / w[k] for m, w in zip(ms_, ws_)]
        d["r_" + k] = med(rs)
        d["r_" + k + "_rng"] = (min(rs), max(rs))
    aa = [hwm(r["M"])["cyc"] / hwm(r["M2"])["cyc"] for r in runs if "M2" in r]
    d["aa_cyc"] = med(aa) if aa else None
    M = {k: med([m[k] for m in ms_]) for k in ms_[0]}
    W = {k: med([w[k] for w in ws_]) for k in ws_[0]}
    d["M"], d["W"] = M, W
    d["regions_M"], d["regions_W"] = M["regions"], W["regions"]
    gap = M["cyc"] - W["cyc"]
    d["gap_cyc"] = gap
    d["ins_part"] = (M["ins"] - W["ins"]) / W["ipc"]
    d["cpi_part"] = M["ins"] * (1 / M["ipc"] - 1 / W["ipc"])
    d["us_region_M"], d["us_region_W"] = 1000 * M["ms"] / M["regions"], 1000 * W["ms"] / max(1, W["regions"])
    return d


# ------------------------------------------------------------------ callgrind
LEVERS = [  # (group, regex on function name), first match wins
    ("clip", r"mplcp::build::clip_flags"),
    ("adjacent", r"mplcp::adjacent"),
    ("rank1+pivot", r"rank1_inner|rank1_members_flat|rank1_case2|null_basis|pivot_measure|Tab::flush|Tab::pivoted|pivot_solve|expand_candidates|build_cand|idx_settled|idx_ctx|tableau_for"),
    ("boxchain", r"boxlp::"),
    ("build_region", r"mplcp::build::|unique_hyperplane_flags|cheb_from"),
]
LEVERS = [(g, re.compile(r)) for g, r in LEVERS]


def cg_problem(p, w):
    res = {}
    for alg in ("mplcp", w):
        for d_ in ("cgall_cache", "cgc"):
            f = f"{RAW}/{d_}/{p}.{alg}.self.txt"
            if os.path.exists(f) or os.path.exists(f + ".gz"):
                break
        else:
            return None
        n = int(open(f.replace(".self.txt", ".nsolves")).read())
        tot, fn = A.parse(f)
        areas = defaultdict(Counter)
        lev = defaultdict(Counter)
        for name, c in fn.items():
            ar = A.area_of(name)
            for k, v in c.items():
                areas[ar][k] += v / n
            if alg == "mplcp":
                g = next((g for g, r in LEVERS if r.search(name)), None)
                if g:
                    for k, v in c.items():
                        lev[g][k] += v / n
        res[alg] = {"n": n, "tot": {k: v / n for k, v in tot.items()}, "areas": {k: dict(v) for k, v in areas.items()}, "lev": {k: dict(v) for k, v in lev.items()}}
    return res


GROUP = {"search": "neighbour", "daqp": "neighbour", "boxchain": "neighbour", "lp": "neighbour", "comb": "neighbour", "pdaqp": "neighbour", "build": "build", "alloc": "alloc", "copy": "copy",
         "hash": "hash", "setup": "setup/other", "other": "setup/other", "linalg": "setup/other"}


def cg_groups(c):
    m, w = c["mplcp"], c[[k for k in c if k != "mplcp"][0]]
    g = defaultdict(float)
    for k in set(m["areas"]) | set(w["areas"]):
        g[GROUP[k]] += m["areas"][k]["Ir"] - w["areas"][k]["Ir"] if k in m["areas"] and k in w["areas"] else (m["areas"].get(k, {}).get("Ir", 0) - w["areas"].get(k, {}).get("Ir", 0))
    return dict(g), m["tot"]["Ir"] - w["tot"]["Ir"]


# ------------------------------------------------------------------ degen_profile
def deg_problem(p, w):
    out = {}
    for alg in ("mplcp", w):
        f = f"{RAW}/deg/{p}.{alg}.txt"
        if not os.path.exists(f):
            continue
        for line in open(f):
            t = line.rstrip("\n").split("\t")
            if t[0] == "deg":
                j = json.loads(t[1])
                P, r = j["prof"], j["reps_kept"]
                if r == 0:
                    continue
                if alg == "mplcp":
                    rows, ex = MP.mplcp_items(P, r)
                elif alg == "parametric_daqp":
                    rows, ex = MP.pd_items(P, r)
                elif alg == "combinatorial":
                    rows, ex = MP.comb_items(P, r)
                else:
                    continue
                tc = ex["total"][0]
                out[alg] = {"ms": j["median_ms"], "rows": {k: {"label": v[0], "n": v[1], "pct_t": 100 * v[2] / tc, "pct_i": 100 * v[3] / ex["total"][1]} for k, v in rows.items()}}
    return out


CLASSMAP = {"1": "search", "2a": "search", "2b": "search", "2c": "search", "3a": "search", "3b": "search", "3c-found": "search", "3c-empty": "search", "4": "search", "5b": "search",
            "5a-empty": "failed builds", "5a-singular": "failed builds", "5a-thin": "failed builds", "5a-undecided": "failed builds", "5a-other": "failed builds",
            "6a": "build (thin)", "6b": "build (other)", "8": "setup", "7": "bookkeeping"}


def main():
    allr = {}
    for r in PROBS:
        p, w = r["problem"], r["winner"]
        d = {"params": int(r["params"]), "regions": r["regions"], "ms": float(r["mplcp_ms"]), "gs7_ratio": float(r["ratio"]), "winner": w, "src": r["source"]}
        d["hw"] = hw_problem(p)
        c = cg_problem(p, w)
        if c:
            d["cg"] = c
            d["cg_groups"], d["cg_dIr"] = cg_groups(c)
        dg = deg_problem(p, w)
        if dg:
            d["deg"] = dg
        allr[p] = d
    json.dump(allr, open(f"{OUT}/all_problems.json", "w"), indent=1, default=float)
    return allr


def category(d):
    """what dominates mplcp's cost relative to the winner"""
    h = d["hw"]
    if h is None:
        return "no counters"
    cpi_dom = h["r_cyc"] - h["r_ins"] > 0.03
    if "cg_groups" in d:
        g = d["cg_groups"]
        top = max(g, key=lambda k: g[k])
        base = {"build": "region build", "neighbour": "neighbour search", "setup/other": "setup and bookkeeping", "alloc": "allocation", "copy": "copy", "hash": "hashing"}[top]
        if cpi_dom:
            return "CPI (cache, branches), then " + base
        return base
    if "deg" in d and "mplcp" in d["deg"]:
        sh = defaultdict(float)
        for k, v in d["deg"]["mplcp"]["rows"].items():
            sh[CLASSMAP.get(k, "bookkeeping")] += v["pct_t"]
        top = max(sh, key=lambda k: sh[k])
        return ("CPI, then " if cpi_dom else "") + f"{top} ({sh[top]:.0f}% of time)"
    return "none"


if __name__ == "__main__":
    allr = main()
    L = ["problem,params,regions,mplcp_ms,gs7_ratio,winner,hw_cyc_ratio,hw_ins_ratio,hw_ipc_ratio,aa,alts,nodes,gap_Mcyc,ins_part_pct,cpi_part_pct,dIr_k,category"]
    for p, d in allr.items():
        h = d["hw"]
        if h:
            L.append(",".join(str(x) for x in [p, d["params"], d["regions"], d["ms"], d["gs7_ratio"], d["winner"], f"{h['r_cyc']:.3f}", f"{h['r_ins']:.3f}", f"{h['r_ipc']:.3f}",
                                                 f"{h['aa_cyc']:.3f}" if h["aa_cyc"] else "", h["alts"], "/".join(sorted(set(h["nodes"]))), f"{h['gap_cyc']/1e6:.3f}",
                                                 f"{100*h['ins_part']/h['gap_cyc']:.0f}" if h["gap_cyc"] else "", f"{100*h['cpi_part']/h['gap_cyc']:.0f}" if h["gap_cyc"] else "",
                                                 f"{d.get('cg_dIr', 0)/1e3:.0f}" if "cg" in d else "", '"' + category(d) + '"']))
    open(f"{OUT}/all_problems.csv", "w").write("\n".join(L) + "\n")
    print("\n".join(L))
