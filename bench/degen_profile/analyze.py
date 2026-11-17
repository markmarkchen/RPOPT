#!/usr/bin/env python3
"""Analysis of the degeneracy profile. Usage: analyze.py <data dir with prof/ and cg/> <results dir>
Writes mplcp_degeneracy_profile.csv, _tables.json (for the LaTeX note) and the two PNGs; prints the markdown tables."""
import json, os, re, statistics, sys, glob

D, OUT = sys.argv[1], sys.argv[2]
PROBS = ["pop_014", "pop_009", "pop_059", "pop_021", "pop_010", "pop_081", "pop_012"]
ROLE = {"pop_014": "loser", "pop_009": "loser", "pop_059": "loser", "pop_021": "loser", "pop_010": "near", "pop_081": "near", "pop_012": "control"}


def load(prob):
    runs = []
    for f in sorted(glob.glob(f"{D}/prof/{prob}.*.txt")):
        r = {"file": f}
        for line in open(f):
            t = line.rstrip("\n").split("\t")
            if t[0] in ("plainM", "plainM2", "plainP"):
                x = t[1].split()
                r[t[0]] = {"ms": float(x[3]), "load_ms": float(x[5]), "presolve_ms": float(x[7])}
            elif t[0] in ("degM", "degP"):
                r[t[0]] = json.loads(t[1])
            elif t[0] == "node":
                r["node"], r["load0"] = t[1], float(t[3])
            elif t[0] == "reps":
                r["reps"] = int(t[1])
            elif t[0] == "load1":
                r["load1"] = float(t[1])
        runs.append(r)
    return runs


def arr3(a, k):
    return a[3 * k], a[3 * k + 1], a[3 * k + 2]


def arr2(a, k):
    return a[2 * k], a[2 * k + 1]


def mplcp_rows(P, reps):
    """list of (id, label, n, cyc, ins) per solve, summing to the solve (cycles and instructions)."""
    fn = P["f_names"]
    F = {n: arr3(P["f_total"], i) for i, n in enumerate(fn)}
    L = {n: arr2(P["f_look"], i) for i, n in enumerate(fn)}
    X = {n: arr2(P["f_test"], i) for i, n in enumerate(fn)}
    E = {n: arr2(P["f_emit"], i) for i, n in enumerate(fn)}
    S = {n: arr3(P["slots"], i) for i, n in enumerate(P["s_names"])}
    B = [arr3(P["builds"], i) for i in range(10)]
    r = float(reps)
    rows = []

    def add(i, lab, n, c, ins):
        rows.append((i, lab, n / r, c / r, ins / r))

    r1 = ["r1_no_member", "r1_all_known", "r1_members_empty", "r1_member_found"]
    add("1", "index-first, entry skip, pop check", F["entry_skip"][0] + F["index_first"][0], F["entry_skip"][1] + F["index_first"][1] + S["pop_check"][1], F["entry_skip"][2] + F["index_first"][2] + S["pop_check"][2])
    add("2a", "nondegenerate, toggle known: scan, lookup", F["nondeg_known"][0], F["nondeg_known"][1], F["nondeg_known"][2])
    add("2b", "nondegenerate, toggle new: scan, emit, pivot", F["nondeg_cand"][0], F["nondeg_cand"][1] + S["resolve_lazy"][1], F["nondeg_cand"][2] + S["resolve_lazy"][2])
    add("2c", "boundary of Theta: scan, no vanishing row", F["theta_boundary"][0], F["theta_boundary"][1], F["theta_boundary"][2])
    a_n = sum(F[k][0] for k in r1)
    a_c = sum(F[k][1] - L[k][0] - X[k][0] - E[k][0] for k in r1)
    a_i = sum(F[k][2] - L[k][1] - X[k][1] - E[k][1] for k in r1)
    add("3a", "zero pivot: scan, dependency mu, sign set", a_n, a_c, a_i)
    b_n = a_n + F["early_all_known"][0]
    b_c = sum(L[k][0] for k in r1) + F["early_all_known"][1]
    b_i = sum(L[k][1] for k in r1) + F["early_all_known"][2]
    add("3b", "zero pivot: member lookups (known)", b_n, b_c, b_i)
    add("3c-found", "zero pivot: member tests, region found", F["r1_member_found"][0], X["r1_member_found"][0] + E["r1_member_found"][0], X["r1_member_found"][1] + E["r1_member_found"][1])
    add("3c-empty", "zero pivot: member tests, all empty", F["r1_members_empty"][0], X["r1_members_empty"][0] + E["r1_members_empty"][0], X["r1_members_empty"][1] + E["r1_members_empty"][1])
    add("4", "ties: walk (pivot_facet)", F["tie_empty"][0] + F["tie_cand"][0], F["tie_empty"][1] + F["tie_cand"][1], F["tie_empty"][2] + F["tie_cand"][2])
    fl = ["cert_skip", "other_empty", "probe_cand"]
    add("5a", "failed region builds (Empty, Thin, Singular, Undecided)", sum(B[k][0] for k in range(2, 10)), sum(B[k][1] for k in range(2, 10)), sum(B[k][2] for k in range(2, 10)))
    add("5b", "certificate skips, probes, other", sum(F[k][0] for k in fl), sum(F[k][1] for k in fl), sum(F[k][2] for k in fl))
    add("6", "successful region builds", B[0][0] + B[1][0], B[0][1] + B[1][1], B[0][2] + B[1][2])
    add("8", "construction inside the solve", S["setup"][0], S["pre"][1] + S["setup"][1], S["pre"][2] + S["setup"][2])
    tot = (S["total"][0], S["total"][1], S["total"][2])
    used_c = sum(x[3] for x in rows)
    used_i = sum(x[4] for x in rows)
    rest_c, rest_i = tot[1] / r - used_c, tot[2] / r - used_i
    rows.append(("7", "per-region bookkeeping and other", 0, rest_c, rest_i))
    parts = {"expand setup": S["exp_setup"], "seen_claim (hashing)": S["seen_claim"], "enqueue": S["enqueue"], "tableau rebuild (no pivot)": S["resolve_other"], "post-solve (unreduce, relabel, Solution)": S["post"]}
    detail7 = {k: (v[0] / r, v[1] / r, v[2] / r) for k, v in parts.items()}
    extra = {"retry_builds": tuple(x / r for x in S["retry"]), "builds_by_code": [tuple(x / r for x in b) for b in B], "regions": S["pop_check"][0] / r, "total": (tot[1] / r, tot[2] / r),
             "facet_ins": (sum(F[k][2] for k in fn) + S["exp_setup"][2]) / r, "test_ins": sum(X[k][1] for k in fn) / r, "tie_ins": (F["tie_empty"][2] + F["tie_cand"][2]) / r,
             "r1_exits": {"no_member": F["r1_no_member"][0] / r, "all_known": F["r1_all_known"][0] / r, "empty": F["r1_members_empty"][0] / r, "found": F["r1_member_found"][0] / r}}
    return rows, detail7, extra


def pdaqp_rows(P, reps):
    S = {n: arr3(P["slots"], i) for i, n in enumerate(P["s_names"])}
    r = float(reps)
    rows = []

    def add(i, lab, n, c, ins):
        rows.append((i, lab, n / r, c / r, ins / r))

    add("p1", "construction (Ldp, initial set)", S["setup"][0], S["pre"][1] + S["setup"][1], S["pre"][2] + S["setup"][2])
    add("p2", "count, LICQ and Gram tests", S["pd_licq_gram"][0], S["pd_licq_gram"][1], S["pd_licq_gram"][2])
    add("p3", "multiplier law and box test", S["pd_law"][0], S["pd_law"][1], S["pd_law"][2])
    add("p4", "DAQP feasibility (two stages)", S["pd_daqp1"][0], S["pd_daqp1"][1] + S["pd_prep"][1] + S["pd_daqp2"][1], S["pd_daqp1"][2] + S["pd_prep"][2] + S["pd_daqp2"][2])
    add("p5", "LP verification after DAQP breakdown", S["pd_lp"][0], S["pd_lp"][1], S["pd_lp"][2])
    add("p6", "region build", S["pd_build"][0], S["pd_build"][1], S["pd_build"][2])
    tot = S["total"]
    used_c = sum(x[3] for x in rows)
    used_i = sum(x[4] for x in rows)
    rows.append(("p7", "candidate generation, hashing, bookkeeping", S["pd_push"][0] / r, tot[1] / r - used_c, tot[2] / r - used_i))
    detail = {"pop": tuple(x / r for x in S["pd_pop"]), "push": tuple(x / r for x in S["pd_push"]), "post": tuple(x / r for x in S["post"])}
    return rows, detail, {"total": (tot[1] / r, tot[2] / r), "results": [x / r for x in P["pd_results"]]}


def agg(results):
    """per-row median over the alternations (a counter glitch in one run is outvoted); the residual row is recomputed from the median totals"""
    med = statistics.median
    base = results[0][0]
    rows = []
    for k, (i, lab, _n, _c, _i) in enumerate(base):
        if i in ("7", "p7"):
            rows.append([i, lab, med(r[0][k][2] for r in results), 0.0, 0.0])
        else:
            rows.append([i, lab, med(r[0][k][2] for r in results), med(r[0][k][3] for r in results), med(r[0][k][4] for r in results)])
    tc = med(r[2]["total"][0] for r in results)
    ti = med(r[2]["total"][1] for r in results)
    for row in rows:
        if row[0] in ("7", "p7"):
            row[3] = tc - sum(x[3] for x in rows if x is not row)
            row[4] = ti - sum(x[4] for x in rows if x is not row)
    extra = dict(results[0][2])
    for k in ("facet_ins", "test_ins", "tie_ins"):
        if k in extra:
            extra[k] = med(r[2][k] for r in results)
    if "r1_exits" in extra:
        extra["r1_exits"] = {k: med(r[2]["r1_exits"][k] for r in results) for k in extra["r1_exits"]}
    extra["total"] = (tc, ti)
    return [tuple(x) for x in rows], results[0][1], extra


def split8(rows, ir_per_solve):
    """class 8 into 8a (initial region, an estimate: its callgrind instructions times class 8's TSC per instruction) and 8b (construction proper).
    ir_per_solve is None when the listing does not resolve initial_region (below 1% of the run): then 8a is zero and 8b is all of class 8."""
    out = []
    for (i, lab, n, c, ins) in rows:
        if i != "8":
            out.append((i, lab, n, c, ins))
            continue
        a_ins = min(ir_per_solve, ins) if ir_per_solve else 0.0
        a_c = c * a_ins / ins if ins else 0.0
        out.append(("8a", "initial region (estimate), incl. start-point search", 1 if a_ins else 0, a_c, a_ins))
        out.append(("8b", "construction proper (dispatch, dedupe, Plcp::new, Seen, queue)", n, c - a_c, ins - a_ins))
    return out


def pick(runs, key):
    """the run whose instrumented total cycles per solve is the median"""
    tc = []
    for r in runs:
        P = r[key]["prof"]
        tc.append(P["slots"][3 * 10 + 1] / r["reps"])
    order = sorted(range(len(runs)), key=lambda i: tc[i])
    return runs[order[len(runs) // 2]]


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
        if not runs:
            continue
        pm = [statistics.median([r["plainM"]["ms"], r["plainM2"]["ms"]]) for r in runs]
        aa = [r["plainM2"]["ms"] / r["plainM"]["ms"] for r in runs]
        pp = [r["plainP"]["ms"] for r in runs]
        ovM = [r["degM"]["median_ms"] / statistics.median([r["plainM"]["ms"], r["plainM2"]["ms"]]) for r in runs]
        ovP = [r["degP"]["median_ms"] / r["plainP"]["ms"] for r in runs]
        d = {"runs": len(runs), "regions": runs[0]["degM"]["regions"], "reps": runs[0]["reps"], "nodes": sorted({r["node"] for r in runs}), "load": [round(r["load0"]) for r in runs],
             "plain_mplcp_ms": statistics.median(pm), "plain_pdaqp_ms": statistics.median(pp), "aa": statistics.median(aa), "ovM": statistics.median(ovM), "ovP": statistics.median(ovP),
             "load_ms": statistics.median([r["plainM"]["load_ms"] for r in runs]), "presolve_ms": statistics.median([r["plainM"]["presolve_ms"] for r in runs]),
             "counter": all(r["degM"]["instr_counter"] for r in runs)}
        d["mrows"], d["m7"], d["mextra"] = agg([mplcp_rows(r["degM"]["prof"], r["reps"]) for r in runs])
        d["prows"], d["p7"], d["pextra"] = agg([pdaqp_rows(r["degP"]["prof"], r["reps"]) for r in runs])
        rm = runs[0]
        d["tsc"] = rm["degM"]["prof"]["tsc_per_ns"]
        for key in ("mrows", "prows"):
            tc = sum(x[3] for x in d[key])
            d[key + "_tc"] = tc
        # callgrind
        for alg, tag in (("mplcp", "cgM"), ("parametric_daqp", "cgP")):
            f = f"{D}/cg/{p}.{alg}.incl.txt"
            d[tag] = cg_parse(f) if os.path.exists(f) else {}
        ir = d["cgM"].get("rpopt::algorithms::mplcp::initial_region")
        d["init_ir"] = ir / 5 if ir else None
        d["mrows"] = split8(d["mrows"], d["init_ir"])
        res[p] = d
    return res


def fmt_rows(rows, tc, ti, plain_ms, tsc):
    out = []
    for (i, lab, n, c, ins) in rows:
        ms = c / tc * plain_ms
        out.append({"id": i, "label": lab, "n": n, "ms": ms, "pct_t": 100 * c / tc, "ins": ins, "pct_i": 100 * ins / ti, "tpi": c / ins if ins else float("nan"),
                    "us_item": ms * 1000 / n if n else float("nan"), "ki_item": ins / n / 1e3 if n else float("nan")})
    return out


def load_ps(prob):
    runs = []
    for f in sorted(glob.glob(f"{D}/ps/{prob}.*.txt")):
        r = {}
        for line in open(f):
            t = line.rstrip("\n").split("\t")
            if t[0] in ("M1", "M0", "P1", "P0"):
                x = t[1].split()
                r[t[0]] = {"ms": float(x[3]), "regions": int(x[2]), "load_ms": float(x[5]), "presolve_ms": float(x[7])}
            elif t[0] in ("D0M", "D0P"):
                r[t[0]] = json.loads(t[1])
            elif t[0] == "removed":
                x = t[1].split()
                r["removed"], r["before"], r["added_ms"] = int(x[2]), int(x[4]), float(x[10])
            elif t[0] == "reps":
                r["reps"] = int(t[1])
        runs.append(r)
    return runs


def presolve_summary():
    med = statistics.median
    out = {}
    for p in PROBS:
        runs = load_ps(p)
        if not runs:
            continue
        e = {"removed": runs[0]["removed"], "before": runs[0]["before"], "added_ms": med(r["added_ms"] for r in runs)}
        for k in ("M1", "M0", "P1", "P0"):
            e[k] = med(r[k]["ms"] for r in runs)
            e[k + "_regions"] = runs[0][k]["regions"]
        e["load_on"] = med(r["M1"]["load_ms"] for r in runs)
        e["load_off"] = med(r["M0"]["load_ms"] for r in runs)
        rows0, _, ex0 = agg([mplcp_rows(r["D0M"]["prof"], r["reps"]) for r in runs])
        e["rows_off"] = rows0
        e["total_off"] = ex0["total"]
        e["ratio_M"] = e["M0"] / e["M1"]
        e["ratio_P"] = e["P0"] / e["P1"]
        out[p] = e
    return out


if __name__ == "__main__":
    res = main()
    os.makedirs(OUT, exist_ok=True)
    tables = {}
    csv = ["instance,solver,class_id,class,ms,pct_time,instructions,pct_instr,count,instr_per_item,tsc_per_instr"]
    for p, d in res.items():
        mt, mi = d["mextra"]["total"]
        pt, pi = d["pextra"]["total"]
        mr = fmt_rows(d["mrows"], mt, mi, d["plain_mplcp_ms"], d["tsc"])
        pr = fmt_rows(d["prows"], pt, pi, d["plain_pdaqp_ms"], d["tsc"])
        tables[p] = {"mplcp": mr, "pdaqp": pr, "mi": mi, "pi": pi, "d": {k: v for k, v in d.items() if k in ("regions", "plain_mplcp_ms", "plain_pdaqp_ms", "aa", "ovM", "ovP", "load_ms", "presolve_ms", "reps", "nodes", "load", "runs", "init_ir")}}
        for solver, rr in (("mplcp", mr), ("parametric_daqp", pr)):
            for x in rr:
                csv.append(f"{p},{solver},{x['id']},\"{x['label']}\",{x['ms']:.5f},{x['pct_t']:.2f},{x['ins']:.0f},{x['pct_i']:.2f},{x['n']:.2f},{(x['ins'] / x['n'] if x['n'] else 0):.0f},{x['tpi']:.3f}")
        csv.append(f"{p},both,construction_outside_solve,\"program constructor incl. presolve (shared, not in the solve)\",{d['load_ms']:.5f},,,,,,")
    open(f"{OUT}/mplcp_degeneracy_profile.csv", "w").write("\n".join(csv) + "\n")
    json.dump({"tables": tables, "cg": {p: {"M": d["cgM"], "P": d["cgP"]} for p, d in res.items()}, "m7": {p: d["m7"] for p, d in res.items()}, "p7": {p: d["p7"] for p, d in res.items()},
               "extra": {p: {"m": d["mextra"], "p": d["pextra"]} for p, d in res.items()}, "presolve": presolve_summary()}, open(f"{OUT}/degen_tables.json", "w"), default=str)
    print("wrote csv and json for", list(res))
