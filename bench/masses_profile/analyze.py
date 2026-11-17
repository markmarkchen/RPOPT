#!/usr/bin/env python3
"""Analysis of the masses profile. Usage: analyze.py <data dir with prof/, log/, cg/> <results dir>
Writes mplcp_masses_profile.csv and masses_tables.json (read by report.py and plot.py)."""
import glob, json, os, re, statistics, sys

D, OUT = sys.argv[1], sys.argv[2]
PROBS = ["masses3_N2", "masses4_N2", "masses5_N2", "masses6_N2", "masses3_N4", "masses4_N3", "masses5_N3", "masses4_N4"]
med = statistics.median
THIN = 1e-6


def load(prob):
    runs = []
    for f in sorted(glob.glob(f"{D}/prof/{prob}.*.txt")):
        r = {"file": f, "alt": int(f.split(".")[-2])}
        for line in open(f):
            t = line.rstrip("\n").split("\t")
            if t[0] in ("plainM", "plainM2", "plainP", "plainC"):
                x = t[1].split()
                r[t[0]] = {"ms": float(x[3]), "regions": int(x[2]), "load_ms": float(x[5]), "presolve_ms": float(x[7])}
            elif t[0] in ("degM", "degP", "degC"):
                r[t[0]] = json.loads(t[1])
            elif t[0] == "node":
                r["node"], r["load0"], r["cpu"] = t[1], float(t[3]), t[5]
            elif t[0] == "reps":
                r["reps"] = int(t[1])
            elif t[0] == "load1":
                r["load1"] = float(t[1])
        runs.append(r)
    return runs


def a3(a, k):
    return a[3 * k], a[3 * k + 1], a[3 * k + 2]


def a2(a, k):
    return a[2 * k], a[2 * k + 1]


def mplcp_items(P, r):
    """dict id -> [label, n, cyc, ins] per solve; sums to the solve with the remainder row '7'."""
    fn = P["f_names"]
    F = {n: a3(P["f_total"], i) for i, n in enumerate(fn)}
    L = {n: a2(P["f_look"], i) for i, n in enumerate(fn)}
    X = {n: a2(P["f_test"], i) for i, n in enumerate(fn)}
    E = {n: a2(P["f_emit"], i) for i, n in enumerate(fn)}
    Fs = {n: a3(P["f_total_sat"], i) for i, n in enumerate(fn)}
    Ls = {n: a2(P["f_look_sat"], i) for i, n in enumerate(fn)}
    Xs = {n: a2(P["f_test_sat"], i) for i, n in enumerate(fn)}
    Es = {n: a2(P["f_emit_sat"], i) for i, n in enumerate(fn)}
    S = {n: a3(P["slots"], i) for i, n in enumerate(P["s_names"])}
    B = [a3(P["builds"], i) for i in range(10)]
    BT = a3(P["built_thin"], 0)
    r = float(r)
    rows = {}

    def add(i, lab, n, c, ins):
        rows[i] = [lab, n / r, c / r, ins / r]

    r1 = ["r1_no_member", "r1_all_known", "r1_members_empty", "r1_member_found"]
    add("1", "index-first, entry skip, pop check", F["entry_skip"][0] + F["index_first"][0], F["entry_skip"][1] + F["index_first"][1] + S["pop_check"][1], F["entry_skip"][2] + F["index_first"][2] + S["pop_check"][2])
    add("2a", "nondegenerate, toggle known", F["nondeg_known"][0], F["nondeg_known"][1], F["nondeg_known"][2])
    add("2b", "nondegenerate, toggle new (scan, emit, pivot)", F["nondeg_cand"][0], F["nondeg_cand"][1] + S["resolve_lazy"][1], F["nondeg_cand"][2] + S["resolve_lazy"][2])
    add("2c", "boundary of Theta", F["theta_boundary"][0], F["theta_boundary"][1], F["theta_boundary"][2])

    def zp(FF, LL, XX, EE):
        a_n = sum(FF[k][0] for k in r1)
        a_c = sum(FF[k][1] - LL[k][0] - XX[k][0] - EE[k][0] for k in r1)
        a_i = sum(FF[k][2] - LL[k][1] - XX[k][1] - EE[k][1] for k in r1)
        b_c = sum(LL[k][0] for k in r1) + FF["early_all_known"][1]
        b_i = sum(LL[k][1] for k in r1) + FF["early_all_known"][2]
        cf = (FF["r1_member_found"][0], XX["r1_member_found"][0] + EE["r1_member_found"][0], XX["r1_member_found"][1] + EE["r1_member_found"][1])
        ce = (FF["r1_members_empty"][0], XX["r1_members_empty"][0] + EE["r1_members_empty"][0], XX["r1_members_empty"][1] + EE["r1_members_empty"][1])
        return {"3a": (a_n, a_c, a_i), "3b": (a_n + FF["early_all_known"][0], b_c, b_i), "3c-found": cf, "3c-empty": ce}

    z_all = zp(F, L, X, E)
    z_sat = zp(Fs, Ls, Xs, Es)
    labs = {"3a": "zero pivot: scan, dependency, signs", "3b": "zero pivot: member lookups", "3c-found": "zero pivot: member tests, region found", "3c-empty": "zero pivot: member tests, all empty"}
    for k in ("3a", "3b", "3c-found", "3c-empty"):
        add(k, labs[k], *z_all[k])
    add("4", "ties: walk (pivot_facet)", F["tie_empty"][0] + F["tie_cand"][0], F["tie_empty"][1] + F["tie_cand"][1], F["tie_empty"][2] + F["tie_cand"][2])
    add("5a-empty", "failed build: Empty", *B[2])
    add("5a-singular", "failed build: Singular", *B[3])
    add("5a-thin", "failed build: Thin (final)", *B[4])
    add("5a-undecided", "failed build: Undecided", *B[5])
    add("5a-other", "failed build: margin, forced, release margin", sum(B[k][0] for k in (6, 7, 8, 9)), sum(B[k][1] for k in (6, 7, 8, 9)), sum(B[k][2] for k in (6, 7, 8, 9)))
    fl = ["cert_skip", "other_empty", "probe_cand"]
    add("5b", "certificate skips, probes, other facet exits", sum(F[k][0] for k in fl), sum(F[k][1] for k in fl), sum(F[k][2] for k in fl))
    nb = [B[0][i] + B[1][i] for i in range(3)]
    add("6a", "successful builds, thin (radius < 1e-6)", BT[0], BT[1], BT[2])
    add("6b", "successful builds, other", nb[0] - BT[0], nb[1] - BT[1], nb[2] - BT[2])
    add("8", "construction inside the solve (incl. initial region)", S["setup"][0], S["pre"][1] + S["setup"][1], S["pre"][2] + S["setup"][2])
    tot = S["total"]
    rows["7"] = ["bookkeeping and other", 0.0, tot[1] / r - sum(v[2] for v in rows.values()), tot[2] / r - sum(v[3] for v in rows.values())]
    # zero pivot by region type
    zsat = {}
    for tag, z in (("sat", z_sat), ("non", {k: tuple(z_all[k][i] - z_sat[k][i] for i in range(3)) for k in z_all})):
        zsat[tag] = {k: [v[0] / r, v[1] / r, v[2] / r] for k, v in z.items()}
    rg = [a3(P["regions_sat"], k) for k in (0, 1)]
    # builds by sub-phase and outcome group
    ns = len(P["sub_names"])
    bs = [[a3(P["build_sub"], c * ns + k) for k in range(ns)] for c in range(10)]
    grp = {}
    for name, codes in (("built", (0, 1)), ("failed", (2, 3, 4, 5, 6, 7, 8, 9))):
        tot_b = [sum(B[c][i] for c in codes) for i in range(3)]
        subs = {P["sub_names"][k]: [sum(bs[c][k][i] for c in codes) / r for i in range(3)] for k in range(ns)}
        grp[name] = {"total": [x / r for x in tot_b], "subs": subs}
    ex = {"retry": [x / r for x in S["retry"]], "regions_sat": [[x / r for x in g] for g in rg], "zsat": zsat, "builds_by_code": [[x / r for x in b] for b in B], "bgroups": grp,
          "regions": S["pop_check"][0] / r, "total": (tot[1] / r, tot[2] / r), "tsc": P["tsc_per_ns"]}
    return rows, ex


def pd_items(P, r):
    S = {n: a3(P["slots"], i) for i, n in enumerate(P["s_names"])}
    r = float(r)
    rows = {}

    def add(i, lab, n, c, ins):
        rows[i] = [lab, n / r, c / r, ins / r]

    add("p1", "construction (Ldp, initial set)", S["setup"][0], S["pre"][1] + S["setup"][1], S["pre"][2] + S["setup"][2])
    add("p2", "count, LICQ and Gram tests", S["pd_licq_gram"][0], S["pd_licq_gram"][1], S["pd_licq_gram"][2])
    add("p3", "multiplier law and box test", S["pd_law"][0], S["pd_law"][1], S["pd_law"][2])
    add("p4", "DAQP feasibility (two stages)", S["pd_daqp1"][0], S["pd_daqp1"][1] + S["pd_prep"][1] + S["pd_daqp2"][1], S["pd_daqp1"][2] + S["pd_prep"][2] + S["pd_daqp2"][2])
    add("p5", "LP verification after DAQP breakdown", S["pd_lp"][0], S["pd_lp"][1], S["pd_lp"][2])
    add("p6", "region build", S["pd_build"][0], S["pd_build"][1], S["pd_build"][2])
    tot = S["total"]
    rows["p7"] = ["candidate generation, hashing, bookkeeping", S["pd_push"][0] / r, tot[1] / r - sum(v[2] for v in rows.values()), tot[2] / r - sum(v[3] for v in rows.values())]
    return rows, {"total": (tot[1] / r, tot[2] / r), "results": [x / r for x in P["pd_results"]], "tsc": P["tsc_per_ns"]}


def comb_items(P, r):
    S = {n: a3(P["slots"], i) for i, n in enumerate(P["s_names"])}
    r = float(r)
    rows = {}

    def add(i, lab, n, c, ins):
        rows[i] = [lab, n / r, c / r, ins / r]

    add("c0", "dispatch and setup (before the enumeration)", S["setup"][0], S["pre"][1] + S["setup"][1], S["pre"][2] + S["setup"][2])
    add("c1", "candidate generation, pruning-list test", *S["c_enum"])
    add("c2", "multiplier law and rank test of the child", *S["c_rank"])
    add("c3", "witness tightness tests", *S["c_wit"])
    add("c4", "feasibility LP (when no witness)", *S["c_lp"])
    add("c5", "region build, region returned", *S["c_build"])
    add("c6", "region build, none returned (empty or lower dimensional)", *S["c_build_none"])
    add("c7", "pruning list, region and parent lists", *S["c_book"])
    tot = S["total"]
    rows["c8"] = ["remainder (post-solve, loop overhead, hook cost)", 0.0, tot[1] / r - sum(v[2] for v in rows.values()), tot[2] / r - sum(v[3] for v in rows.values())]
    return rows, {"total": (tot[1] / r, tot[2] / r), "tsc": P["tsc_per_ns"]}


def agg(per_alt, rem):
    """median over the alternations of every item; the remainder row is recomputed from the median totals"""
    ids = list(per_alt[0][0].keys())
    rows = {}
    for i in ids:
        rows[i] = [per_alt[0][0][i][0], med(p[0][i][1] for p in per_alt), med(p[0][i][2] for p in per_alt), med(p[0][i][3] for p in per_alt)]
    tc = med(p[1]["total"][0] for p in per_alt)
    ti = med(p[1]["total"][1] for p in per_alt)
    rows[rem][2] = tc - sum(v[2] for k, v in rows.items() if k != rem)
    rows[rem][3] = ti - sum(v[3] for k, v in rows.items() if k != rem)
    ex = dict(per_alt[0][1])
    ex["total"] = (tc, ti)
    # nested extras (zsat, bgroups, regions_sat, retry): median entry by entry
    if "zsat" in ex:
        for tag in ex["zsat"]:
            for k in ex["zsat"][tag]:
                ex["zsat"][tag][k] = [med(p[1]["zsat"][tag][k][j] for p in per_alt) for j in range(3)]
        ex["regions_sat"] = [[med(p[1]["regions_sat"][g][j] for p in per_alt) for j in range(3)] for g in (0, 1)]
        ex["retry"] = [med(p[1]["retry"][j] for p in per_alt) for j in range(3)]
        for g in ex["bgroups"]:
            ex["bgroups"][g]["total"] = [med(p[1]["bgroups"][g]["total"][j] for p in per_alt) for j in range(3)]
            for s in ex["bgroups"][g]["subs"]:
                ex["bgroups"][g]["subs"][s] = [med(p[1]["bgroups"][g]["subs"][s][j] for p in per_alt) for j in range(3)]
        ex["builds_by_code"] = [[med(p[1]["builds_by_code"][c][j] for p in per_alt) for j in range(3)] for c in range(10)]
    return rows, ex


def fmt(rows, tc, ti, plain_ms):
    out = []
    for i, (lab, n, c, ins) in rows.items():
        ms = c / tc * plain_ms
        out.append({"id": i, "label": lab, "n": n, "ms": ms, "pct_t": 100 * c / tc, "ins": ins, "pct_i": 100 * ins / ti, "tpi": c / ins if ins else float("nan"), "us_item": ms * 1000 / n if n else float("nan"), "ki_item": ins / n / 1e3 if n else float("nan")})
    return out


def parse_log(path):
    """mplcp log: B (built: set, cyc, ins, code, radius), F (failed), X (expand cost); pd log: P (set, cyc, ins)."""
    B, F, X, Pd = {}, [], {}, {}
    for line in open(path):
        t = line.rstrip("\n").split("\t")
        if not t or not t[0]:
            continue
        if t[0] == "B":
            B[t[1]] = (float(t[2]), float(t[3]), float(t[5]))
        elif t[0] == "F":
            F.append((t[1], float(t[2]), float(t[3]), int(t[4])))
        elif t[0] == "X":
            X[t[1]] = (float(t[2]), float(t[3]))
        elif t[0] == "P":
            Pd[t[1]] = (float(t[2]), float(t[3]))
    return B, F, X, Pd


def missed(prob, scale_m, tsc, plain_m_ms, tot_m_cyc):
    fm, fp = f"{D}/log/{prob}.mplcp.log", f"{D}/log/{prob}.pd.log"
    if not (os.path.exists(fm) and os.path.exists(fp)):
        return None
    B, F, X, _ = parse_log(fm)
    _, _, _, Pd = parse_log(fp)
    both = [s for s in B if s in Pd]
    only_m = [s for s in B if s not in Pd]
    only_p = [s for s in Pd if s not in B]
    cyc_ms = lambda c: c / tsc / 1e6 * scale_m
    cost = lambda ss: (sum(B[s][0] + X.get(s, (0, 0))[0] for s in ss), sum(B[s][1] + X.get(s, (0, 0))[1] for s in ss))
    thin = lambda ss: [s for s in ss if B[s][2] < THIN]
    res = {"mplcp_regions": len(B), "pd_regions": len(Pd), "both": len(both), "only_mplcp": len(only_m), "only_pd": len(only_p), "only_mplcp_thin": len(thin(only_m)), "thin_total": len(thin(list(B))),
           "only_mplcp_radius_min": min((B[s][2] for s in only_m), default=float("nan")), "only_mplcp_radius_max": max((B[s][2] for s in only_m), default=float("nan"))}
    for tag, ss in (("both", both), ("only_mplcp", only_m), ("only_mplcp_thin", thin(only_m)), ("thin_in_both", thin(both))):
        c, i = cost(ss)
        res[tag + "_ms"] = cyc_ms(c)
        res[tag + "_ins"] = i
        res[tag + "_ms_per_region"] = cyc_ms(c) / len(ss) if ss else float("nan")
        res[tag + "_ins_per_region"] = i / len(ss) if ss else float("nan")
    # build and expand parts of the missed set
    res["only_mplcp_build_ms"] = cyc_ms(sum(B[s][0] for s in only_m))
    res["only_mplcp_expand_ms"] = cyc_ms(sum(X.get(s, (0, 0))[0] for s in only_m))
    # pd: per-region cost on the regions both find, all pd regions
    pc = lambda ss: (sum(Pd[s][0] for s in ss), sum(Pd[s][1] for s in ss))
    pm = lambda c: c / tsc / 1e6
    c, i = pc(both)
    res["pd_on_both_cyc"], res["pd_on_both_ins"] = c, i
    c, i = pc(list(Pd))
    res["pd_all_cyc"], res["pd_all_ins"] = c, i
    # build cost by radius bin (successful builds of the logged solve, retry included; expand cost of the region next to it)
    edges = [(0, 1e-8, "< 1e-8"), (1e-8, 1e-6, "1e-8 to 1e-6"), (1e-6, 1e-4, "1e-6 to 1e-4"), (1e-4, 1e-2, "1e-4 to 1e-2"), (1e-2, 1e99, ">= 1e-2")]
    bins = []
    for lo, hi, lab in edges:
        ss = [s for s in B if lo <= B[s][2] < hi]
        bins.append({"bin": lab, "n": len(ss), "build_ms": cyc_ms(sum(B[s][0] for s in ss)), "build_ins": sum(B[s][1] for s in ss), "expand_ms": cyc_ms(sum(X.get(s, (0, 0))[0] for s in ss)), "expand_ins": sum(X.get(s, (0, 0))[1] for s in ss),
                     "in_pd": sum(1 for s in ss if s in Pd)})
    res["bins"] = bins
    # failed builds of the logged mplcp solve
    res["failed_builds"] = len(F)
    res["failed_ms"] = cyc_ms(sum(f[1] for f in F))
    res["failed_ins"] = sum(f[2] for f in F)
    res["mplcp_logged_total_ms"] = cyc_ms(tot_m_cyc)
    return res


def cg_parse(path):
    d = {}
    for line in open(path):
        m = re.match(r"^\s*([\d,]+) \(\s*[\d.]+%\)\s+(.*)$", line)
        if not m:
            continue
        ir = int(m.group(1).replace(",", ""))
        rest = m.group(2)
        if "[/" not in rest:
            continue
        name = rest.split(" [")[0]
        name = name.split(":", 1)[-1] if ":" in name else name
        d[name] = max(d.get(name, 0), ir)
    return d


def main():
    res = {}
    for p in PROBS:
        runs = load(p)
        if not runs or not all(k in runs[0] for k in ("degM", "degP", "degC")):
            continue
        d = {"runs": len(runs), "reps": runs[0]["reps"], "nodes": sorted({r["node"] for r in runs}), "load": [round(r["load0"]) for r in runs], "cpus": [r["cpu"] for r in runs]}
        d["regions"] = {"mplcp": runs[0]["degM"]["regions"], "pd": runs[0]["degP"]["regions"], "comb": runs[0]["degC"]["regions"]}
        pm = [med([r["plainM"]["ms"], r["plainM2"]["ms"]]) for r in runs]
        d["plain"] = {"mplcp": med(pm), "pd": med(r["plainP"]["ms"] for r in runs), "comb": med(r["plainC"]["ms"] for r in runs)}
        d["aa"] = med(r["plainM2"]["ms"] / r["plainM"]["ms"] for r in runs)
        d["aa_all"] = [r["plainM2"]["ms"] / r["plainM"]["ms"] for r in runs]
        d["ov"] = {"mplcp": med(r["degM"]["median_ms"] / med([r["plainM"]["ms"], r["plainM2"]["ms"]]) for r in runs), "pd": med(r["degP"]["median_ms"] / r["plainP"]["ms"] for r in runs), "comb": med(r["degC"]["median_ms"] / r["plainC"]["ms"] for r in runs)}
        d["kept"] = {k: [r[k]["reps_kept"] for r in runs] for k in ("degM", "degP", "degC")}
        d["rejected"] = {k: [len(r[k]["rejected"]) for r in runs] for k in ("degM", "degP", "degC")}
        d["glitches"] = {k: sum(sum(r[k]["glitches"]) for r in runs) for k in ("degM", "degP", "degC")}
        d["load_ms"] = med(r["plainM"]["load_ms"] for r in runs)
        d["ratios"] = {"M_over_P": d["plain"]["mplcp"] / d["plain"]["pd"], "M_over_C": d["plain"]["mplcp"] / d["plain"]["comb"]}
        d["mrows"], d["mex"] = agg([mplcp_items(r["degM"]["prof"], r["degM"]["reps_kept"]) for r in runs], "7")
        d["prows"], d["pex"] = agg([pd_items(r["degP"]["prof"], r["degP"]["reps_kept"]) for r in runs], "p7")
        d["crows"], d["cex"] = agg([comb_items(r["degC"]["prof"], r["degC"]["reps_kept"]) for r in runs], "c8")
        for k, ex in (("m", d["mex"]), ("p", d["pex"]), ("c", d["cex"])):
            ex["total_ms_instr"] = ex["total"][0] / ex["tsc"] / 1e6
        d["miss"] = missed(p, d["plain"]["mplcp"] / d["mex"]["total_ms_instr"], d["mex"]["tsc"], d["plain"]["mplcp"], d["mex"]["total"][0])
        for alg, tag in (("mplcp", "cgM"), ("parametric_daqp", "cgP"), ("combinatorial", "cgC")):
            f = f"{D}/cg/{p}.{alg}.incl.txt"
            d[tag] = cg_parse(f) if os.path.exists(f) else {}
        res[p] = d
    return res


if __name__ == "__main__":
    res = main()
    os.makedirs(OUT, exist_ok=True)
    tables = {}
    csv = ["instance,solver,class_id,class,ms,pct_time,instructions,pct_instr,count,instr_per_item,tsc_per_instr"]
    for p, d in res.items():
        tm, im = d["mex"]["total"]
        tp, ip = d["pex"]["total"]
        tcc, ic = d["cex"]["total"]
        mr = fmt(d["mrows"], tm, im, d["plain"]["mplcp"])
        pr = fmt(d["prows"], tp, ip, d["plain"]["pd"])
        cr = fmt(d["crows"], tcc, ic, d["plain"]["comb"])
        tables[p] = {"mplcp": mr, "pd": pr, "comb": cr, "mi": im, "pi": ip, "ci": ic, "d": {k: v for k, v in d.items() if k not in ("mrows", "prows", "crows", "cgM", "cgP", "cgC")}}
        for solver, rr in (("mplcp", mr), ("parametric_daqp", pr), ("combinatorial", cr)):
            for x in rr:
                csv.append(f"{p},{solver},{x['id']},\"{x['label']}\",{x['ms']:.5f},{x['pct_t']:.2f},{x['ins']:.0f},{x['pct_i']:.2f},{x['n']:.2f},{(x['ins'] / x['n'] if x['n'] else 0):.0f},{x['tpi']:.3f}")
    open(f"{OUT}/mplcp_masses_profile.csv", "w").write("\n".join(csv) + "\n")
    json.dump({"tables": tables, "cg": {p: {"M": d["cgM"], "P": d["cgP"], "C": d["cgC"]} for p, d in res.items()}}, open(f"{OUT}/masses_tables.json", "w"), default=str)
    print("wrote csv and json for", list(res))
