#!/usr/bin/env python3
# usage: analyze.py <census.json> <results dir with mplcp_goal_status_{4,5}.md>   (census.json from merge.py)
# Prints the numbers of bench/results/presolve_census.md as markdown tables.
import json, re, statistics as st, sys

R = json.load(open(sys.argv[1]))
RES = sys.argv[2]
base = {v["key"][:-5]: v for v in R.values() if v["key"].endswith(".base") and not v["key"].startswith("control")}
var = {k: v for k, v in R.items() if not k.endswith(".base")}


def solve_ms():
    out = {}
    for fn in ["mplcp_goal_status_4.md", "mplcp_goal_status_5.md"]:  # GS5 overrides GS4
        hdr = False
        for l in open(f"{RES}/{fn}"):
            if l.startswith("| params | problem | regions | mplcp ms"):
                hdr = True
                continue
            if hdr and l.startswith("|---"):
                continue
            if hdr and l.startswith("|"):
                c = [x.strip() for x in l.strip().strip("|").split("|")]
                try:
                    out[c[1]] = float(c[3])
                except ValueError:
                    pass
            elif hdr:
                hdr = False
    return out


S = solve_ms()


def med(x):
    return st.median(x) if x else float("nan")


def tab(h, rows):
    print("| " + " | ".join(h) + " |")
    print("|" + "|".join("---:" if i else "---" for i in range(len(h))) + "|")
    for r in rows:
        print("| " + " | ".join(str(c) for c in r) + " |")
    print()


def fm(x, d=2):
    return f"{x:.{d}f}"


def g(v, *path):
    for p in path:
        v = v.get(p) if isinstance(v, dict) else None
        if v is None:
            return None
    return v


n = len(base)
print(f"programs: {n} base, {len(var)} walk variants, solve times known for {sum(1 for k in base if k in S)}\n")

# 1 equality rows
print("## 1 equality rows")
rows = [(k, v["dims"]["nx"], v["dims"]["nt"], v["dims"]["neq_orig"], v["dims"]["neq"], v["dims"]["eq_rank"]) for k, v in sorted(base.items()) if v["dims"]["neq_orig"] or v["dims"]["neq"]]
tab(["problem", "nx", "nt", "eq rows (input)", "eq rows (after base_processing)", "rank of eq rows"], rows)

# 2 implicit
print("## 2 implicit equalities (relative-interior LP)")
imp = [(k, v["implicit"]) for k, v in base.items()]
print("problems with implicit equalities:", sum(1 for k, i in imp if i["n_implicit"]), "; status not ok:", sum(1 for k, i in imp if i["status"] != "ok"), "; unverified:", sum(1 for k, i in imp if i["unverified"]))
ts = sorted((i["t_final"], k) for k, i in imp if i["t_final"] is not None)
print("final t* (largest common slack): min", ts[0], "median", fm(med([t for t, _ in ts]), 3), "; ten smallest:", ", ".join(f"{k} {t:.3f}" for t, k in ts[:10]))
print("LPs", sum(i["lps"] for _, i in imp), "ms total", fm(sum(i["ms"] for _, i in imp)), "max", max((i["ms"], k) for k, i in imp))
print()

# 3 A_t rows
print("## 3 A_t rows")
rows = []
for k, v in sorted(base.items()):
    t, d, s = v["theta_rows"], v.get("theta_rows_default", {}), v["strong"]
    if t.get("mt", 0) == 0:
        continue
    if t["implied_by_program"] or t["implied_by_at"] or d.get("implied_by_program"):
        rows.append((k, t["mt"], t["implied_by_at"], t["implied_by_program"], s["strong_at"], len(set(t["rows_prog"]) & set(s["rows_at"])), d.get("mt"), d.get("implied_by_at"), d.get("implied_by_program"), t["undecided_prog"] + t["undecided_at"]))
tab(["problem", "mt", "implied by A_t", "implied by program", "strongly red. (never tight)", "both", "mt after process_constraints", "implied by A_t", "implied by program", "undecided"], rows)
T = [v["theta_rows"] for v in base.values() if v["theta_rows"].get("mt", 0)]
D = [v["theta_rows_default"] for v in base.values() if v.get("theta_rows_default", {}).get("mt", 0)]
print("before process_constraints: problems with mt>0", len(T), "; implied by A_t", sum(1 for t in T if t["implied_by_at"]), "problems", sum(t["implied_by_at"] for t in T), "rows; implied by program", sum(1 for t in T if t["implied_by_program"]), "problems", sum(t["implied_by_program"] for t in T), "rows of", sum(t["mt"] for t in T))
print("after process_constraints: problems", len(D), "; implied by A_t", sum(1 for t in D if t["implied_by_at"]), "problems", sum(t["implied_by_at"] for t in D), "rows; implied by program", sum(1 for t in D if t["implied_by_program"]), "problems", sum(t["implied_by_program"] for t in D), "rows of", sum(t["mt"] for t in D))
print("cost ms (before): at-only total", fm(sum(t["ms_at"] for t in T)), "max", fm(max(t["ms_at"] for t in T)), "program total", fm(sum(t["ms_prog"] for t in T)), "max", max((t["ms_prog"], t["name"]) for t in T), "LPs", sum(t["lps_at"] + t["lps_prog"] for t in T))
print("cost ms (after): program total", fm(sum(t["ms_prog"] for t in D)), "max", max((t["ms_prog"], t["name"]) for t in D))
print()

# 4 strongly redundant and implied
print("## 4 strongly redundant rows and implied rows")
sa = [(k, v["strong"], v["implied"], v["implied_default"], v["load"]) for k, v in sorted(base.items())]
print("A rows strongly redundant after base_processing: problems", sum(1 for _, s, *_ in sa if s["strong_a"]), "rows", sum(s["strong_a"] for _, s, *_ in sa), "of", sum(s["m"] for _, s, *_ in sa))
print("A_t rows strongly redundant: problems", sum(1 for _, s, *_ in sa if s["strong_at"]), "rows", sum(s["strong_at"] for _, s, *_ in sa), "of", sum(s["mt"] for _, s, *_ in sa))
print("implied_rows_cert before process_constraints: problems", sum(1 for _, s, i, *_ in sa if i["implied"]), "rows", sum(i["implied"] for _, s, i, *_ in sa), "; strong rows caught", sum(i["both"] for _, s, i, *_ in sa), "; strong rows missed", sum(i["strong_not_implied"] for _, s, i, *_ in sa), "; implied but not strong", sum(i["implied_not_strong"] for _, s, i, *_ in sa), "; undecided", sum(i["undecided"] for _, s, i, *_ in sa), "uncertified", sum(i["uncertified"] for _, s, i, *_ in sa))
print("implied_rows_cert on the default-loaded program: problems", sum(1 for _, s, i, d, _l in sa if d["implied"]), "rows", sum(d["implied"] for _, s, i, d, _l in sa), "of", sum(d["m"] for _, s, i, d, _l in sa), "; undecided", sum(d["undecided"] for *_, d, _l in sa), "uncertified", sum(d["uncertified"] for *_, d, _l in sa))
print("process_constraints cost: ms total", fm(sum(l["ms_with_process_constraints"] - 0 for *_, l in sa)), "LPs", sum(l["lps_with_process_constraints"] for *_, l in sa))
print("strong stage ms total", fm(sum(s["ms"] for _, s, *_ in sa)), "max", max((s["ms"], k) for k, s, *_ in sa), "; implied ms total", fm(sum(i["ms"] for _, s, i, *_ in sa)), "max", max((i["ms"], k) for k, s, i, *_ in sa), "; implied default ms total", fm(sum(d["ms"] for *_, d, _l in sa)), "max", max((d["ms"], k) for k, *_, d, _l in sa))
print()
rows = []
for k, s, i, d, l in sa:
    if d["implied"]:
        rows.append((k, d["m"], d["implied"], fm(d["ms"], 2), fm(S[k], 1) if k in S else "", fm(100 * d["ms"] / S[k], 2) if k in S else ""))
rows.sort(key=lambda r: -int(r[2]))
print("default-loaded programs where implied_rows_cert still finds rows (top 25 by count):")
tab(["problem", "rows m", "implied rows", "test ms", "mplcp ms", "test / solve %"], rows[:25])
print(f"({len(rows)} problems in all)\n")
ratios = [(100 * d["ms"] / S[k], k) for k, s, i, d, l in sa if k in S]
print("test ms / mplcp ms %: median", fm(med([r for r, _ in ratios]), 3), "max", max(ratios))
print()

# 5 / 6 dims
print("## 5 parameter dimension, 6 variable dimension")
rows = [(k, v["dims"]["nx"], v["dims"]["nt"], v["dims"]["rank_fh"], v["dims"]["rank_fh_at"], v["dims"]["null_dim"], v["dims"]["at_rows_touching_null"], v["dims"]["rank_at_on_null"], v["dims"]["mt"], v["implicit"]["hull_theta_dim"]) for k, v in sorted(base.items()) if v["dims"]["rank_fh"] < v["dims"]["nt"] or v["dims"]["zero_theta_cols"] or v["implicit"]["hull_theta_dim"] != v["dims"]["nt"]]
tab(["problem", "nx", "nt", "rank [F;H]", "rank [F;H;A_t]", "null dim", "A_t rows touching null", "rank of A_t on null", "mt", "hull dim of Theta"], rows)
print("nt:", sorted(set(v["dims"]["nt"] for v in base.values())), "; zero theta columns (F,H,A_t): problems", sum(1 for v in base.values() if v["dims"]["zero_theta_cols"]), "; (F,H only):", sum(1 for v in base.values() if v["dims"]["zero_theta_cols_fh"]))
print("rank A < nx:", sum(1 for v in base.values() if v["dims"]["rank_a"] < v["dims"]["nx"]), "; zero x columns in A:", sum(1 for v in base.values() if v["dims"]["zero_x_cols_a"]))
print("nx: min", min(v["dims"]["nx"] for v in base.values()), "median", med([v["dims"]["nx"] for v in base.values()]), "max", max(v["dims"]["nx"] for v in base.values()))
print("x eliminated by equalities + implicit rows (hull): problems", sum(1 for v in base.values() if (v["implicit"]["x_eliminated"] or 0) > 0), [(k, v["implicit"]["x_eliminated"], v["implicit"]["x_rank_eq_implicit"]) for k, v in base.items() if (v["implicit"]["x_eliminated"] or 0) > 0])
print()

# 7 scale
print("## 7 scale spread")
sc = {k: v["scale"] for k, v in base.items()}
tb = [(g(s, "theta_box_width", "ratio"), k) for k, s in sc.items() if g(s, "theta_box_width", "ratio") is not None]
print("theta box width max/min: problems with finite ratio", len(tb), "; ratio > 1 :", sum(1 for r, _ in tb if r > 1.0 + 1e-9), "; > 10 :", sum(1 for r, _ in tb if r > 10), "; max", max(tb), "; no finite box:", [k for k, s in sc.items() if not s.get("theta_box_finite")])
print("theta box width absolute: min", min(g(s, "theta_box_width", "min") for s in sc.values() if g(s, "theta_box_width", "min") is not None), "max", max(g(s, "theta_box_width", "max") for s in sc.values() if g(s, "theta_box_width", "max") is not None))
qc = sorted(((s["q_cond_nonzero"], k) for k, s in sc.items() if s["q_cond_nonzero"] is not None), reverse=True)
print("Q cond (nonzero sv): median", fm(med([c for c, _ in qc]), 1), "top5", [(k, f"{c:.2e}") for c, k in qc[:5]], "; > 1e3:", sum(1 for c, _ in qc if c > 1e3), "> 1e6:", sum(1 for c, _ in qc if c > 1e6), "of", len(qc), "; Q rank<nx:", sum(1 for k, v in base.items() if v["scale"]["q_rank"] is not None and v["scale"]["q_rank"] < v["dims"]["nx"]), "; LPs (no Q):", sum(1 for s in sc.values() if s["q_cond_nonzero"] is None))
ac = sorted(((s["a_col_norm_ratio_nonzero"], k) for k, s in sc.items() if s["a_col_norm_ratio_nonzero"] is not None), reverse=True)
print("A column norm max/min: median", fm(med([c for c, _ in ac]), 2), "top5", [(k, fm(c, 1)) for c, k in ac[:5]], "; > 10:", sum(1 for c, _ in ac if c > 10), "> 100:", sum(1 for c, _ in ac if c > 100), "; zero columns:", sum(1 for s in sc.values() if g(s, "a_col_norms", "zeros")))
fc = sorted(((g(s, "fh_col_norms", "ratio"), k) for k, s in sc.items() if g(s, "fh_col_norms", "ratio") is not None), reverse=True)
print("[F;H] column norm max/min: median", fm(med([c for c, _ in fc]), 2), "top5", [(k, fm(c, 1)) for c, k in fc[:5]], "; > 10:", sum(1 for c, _ in fc if c > 10), "; with zero columns:", [k for k, s in sc.items() if g(s, "fh_col_norms", "zeros")])
print()
print("walk variants: theta box width (absolute) and column norms of F/H and A_t")
rows = []
for k, v in sorted(var.items()):
    s = v["scale"]
    if "theta" in k or k.endswith("1e-6") and False:
        rows.append((k, g(s, "theta_box_width", "min"), g(s, "theta_box_width", "max"), fm(g(s, "fh_col_norms", "max"), 4), fm(g(s, "fh_col_norms", "min"), 4), fm(g(s, "at_col_norms", "max") or 0, 4)))
tab(["variant", "theta box width min", "max", "[F;H] col norm max", "min", "A_t col norm max"], rows)
print("walk variants: implied rows (A_t), implicit eq, strong rows etc. identical to base?")
chg = []
for k, v in sorted(var.items()):
    b = base[v["key"].split(".")[0]]
    bs = {"theta_rows": "theta_rows_default", "implicit": "implicit"}  # a variant is the default-loaded program
    d = [(st_, v[st_].get(f), b[bs[st_]].get(f)) for st_, f in [("theta_rows", "implied_by_program"), ("implicit", "n_implicit")] if v[st_].get(f) != b[bs[st_]].get(f)]
    if d:
        chg.append((k, d))
print("variants where the A_t-implied or implicit count differs from base:", chg)
print()

# 8 times
print("## 8 time per step (ms, all 163 base programs)")
def col(stage, f="ms"):
    return [v[stage][f] for v in base.values() if stage in v and f in v[stage]]
rows = []
for name, stg, lp in [("implicit equalities", "implicit", "lps"), ("A_t implied (A_t only), before", "theta_rows", "lps_at"), ("A_t implied (program), before", "theta_rows", "lps_prog"),
                      ("strongly redundant (find_redundant_constraints)", "strong", "lps"), ("implied_rows_cert before process_constraints", "implied", "lps"), ("implied_rows_cert default load", "implied_default", "lps")]:
    f = "ms" if stg in ("implicit", "strong", "implied", "implied_default") else ("ms_at" if "A_t only" in name else "ms_prog")
    xs = [(v[stg][f], k) for k, v in base.items() if f in v.get(stg, {})]
    ls = [v[stg][lp] for v in base.values() if lp in v.get(stg, {})]
    rows.append((name, fm(sum(x for x, _ in xs)), fm(med([x for x, _ in xs]), 3), f"{max(xs)[0]:.2f} ({max(xs)[1]})", sum(ls), fm(med(ls), 0)))
tab(["step", "total ms", "median ms", "max ms (problem)", "LPs total", "median LPs"], rows)
solved = [(k, S[k]) for k in base if k in S]
print("programs with a stored mplcp time:", len(solved), "; sum mplcp ms", fm(sum(x for _, x in solved), 0))

# extras
print("## extras")
und = [(k, v["implied_default"]["undecided"]) for k, v in sorted(base.items()) if v["implied_default"]["undecided"]]
print("default-load programs with undecided LPs in the implied pass:", len(und), "total", sum(u for _, u in und), und[:12])
rel = sorted(((g(s, "fh_col_norms", "max") / g(s, "a_col_norms", "min")), (g(s, "fh_col_norms", "min") / g(s, "a_col_norms", "max")), k) for k, s in sc.items() if g(s, "a_col_norms", "min"))
print("[F;H] column norms against A column norms: max(F)/min(A) median", fm(med([r[0] for r in rel]), 2), "max", max(rel)[0::2], "; min(F)/max(A) median", fm(med([r[1] for r in rel]), 2), "min", min((r[1], r[2]) for r in rel))
print("rows m: median", med([v["dims"]["m"] for v in base.values()]), "max", max((v["dims"]["m"], k) for k, v in base.items()), "; mt max", max((v["dims"]["mt"], k) for k, v in base.items()))
print("rows m_orig - m:", sum(v["dims"]["m_orig"] - v["dims"]["m"] for v in base.values()), "in", sum(1 for v in base.values() if v["dims"]["m"] != v["dims"]["m_orig"]), "problems; A_t rows added by base_processing:", sum(v["dims"]["mt"] - v["dims"]["mt_orig"] for v in base.values()))
print("## review additions")
rn = [(v["dims"]["at_row_norm_min"], v["dims"]["at_row_norm_max"], v["dims"]["at_rows_nonunit"], v["dims"]["at_rows_dense_nonunit"], v["dims"]["mt"], k) for k, v in sorted(base.items()) if v["dims"]["mt"]]
print("base A_t row norms: programs with non-unit rows", sum(1 for r in rn if r[2]), "rows", sum(r[2] for r in rn), "dense non-unit", sum(r[3] for r in rn), "of", sum(r[4] for r in rn))
for r in rn:
    if r[2]:
        print("  ", r[5], "min", fm(r[0], 4), "max", fm(r[1], 4), "nonunit", r[2], "dense", r[3], "mt", r[4])
print("variant A_t row norm (min, max, nonunit):", [(k, fm(v["dims"]["at_row_norm_min"], 5), fm(v["dims"]["at_row_norm_max"], 3), v["dims"]["at_rows_nonunit"]) for k, v in sorted(var.items()) if "theta" in k])
print("statuses not ok (all 203):", sum(1 for v in R.values() if v["implicit"]["status"] != "ok"), "unverified:", sum(1 for v in R.values() if v["implicit"]["unverified"]))
print("t* on row:*:1e-6 variants, smallest", sorted((v["implicit"]["t_final"], k) for k, v in var.items() if k.endswith("1e-6") and v["implicit"]["t_final"] is not None)[:4])
print("t* on all variants, smallest", sorted((v["implicit"]["t_final"], k) for k, v in var.items() if v["implicit"]["t_final"] is not None)[:3])
print("undecided A_t tests, before / default:", sum(v["theta_rows"].get("undecided_prog", 0) + v["theta_rows"].get("undecided_at", 0) for v in base.values()), sum(v["theta_rows_default"].get("undecided_prog", 0) + v["theta_rows_default"].get("undecided_at", 0) for v in base.values()))
print("null dims:", sorted(set(v["dims"]["null_dim"] for v in base.values() if v["dims"]["null_dim"])))
ctl = R.get("control_flat.base")
if ctl:
    print("control:", {k: ctl["implicit"][k] for k in ["n_implicit", "in_a", "rows_a", "iters", "t_final", "status", "unverified", "x_eliminated"]}, "m", ctl["dims"]["m"], "neq", ctl["dims"]["neq"])
tot = lambda s, f: sum(v[s][f] for v in base.values() if f in v.get(s, {}))
print("aggregate ms: candidates (implicit + A_t by program, before + implied default)", fm(tot("implicit", "ms") + tot("theta_rows", "ms_prog") + tot("implied_default", "ms")), "; all six rows", fm(tot("implicit", "ms") + tot("theta_rows", "ms_at") + tot("theta_rows", "ms_prog") + tot("strong", "ms") + tot("implied", "ms") + tot("implied_default", "ms")), "; constructor with process_constraints", fm(tot("load", "ms_with_process_constraints")))
sol = [k for k in base if k in S]
print("108 programs: candidates ms", fm(sum(base[k]["implicit"]["ms"] + base[k]["theta_rows"].get("ms_prog", 0) + base[k]["implied_default"]["ms"] for k in sol)), "solve ms", fm(sum(S[k] for k in sol), 0))
print("per-program %: candidates median", fm(med([(base[k]["implicit"]["ms"] + base[k]["theta_rows"].get("ms_prog", 0) + base[k]["implied_default"]["ms"]) / S[k] * 100 for k in sol]), 3), "; implied default alone median", fm(med([base[k]["implied_default"]["ms"] / S[k] * 100 for k in sol]), 3))
print("pop_091 solve", S.get("pop_091"), "di_N30 solve", S.get("di_N30"), "di_N30 implied default ms", base["di_N30"]["implied_default"]["ms"])
print("rows before/after process_constraints: A", sum(v["load"]["rows_before"] for v in base.values()), "->", sum(v["load"]["rows_after"] for v in base.values()), "; A_t", sum(v["load"]["theta_rows_before"] for v in base.values()), "->", sum(v["load"]["theta_rows_after"] for v in base.values()))
