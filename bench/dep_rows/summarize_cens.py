#!/usr/bin/env python3
# summarize_cens.py <cens dir> : markdown tables of the gap_ledger census per problem and variant (decoded counter names)
import json, sys, ast
D = sys.argv[1]
X = ["regions_searched", "facets", "entry_skip", "index_skip", "searched_no_cand", "searched_with_cand", "cands", "fresh", "dup", "built"]
SC = ["with_cand", "th_omega_single", "th_omega_multi", "th_lambda_single", "th_lambda_multi", "th_regular_single", "th_regular_multi", "c1_known_noctx", "c1_known_not_single",
      "c1_known_single_lookup_fail", "c1_known_single_slot_not_built", "r1_pm_empty", "r1_all_known", "r1_members_empty", "cert_skip", "walk_empty", "other_empty"]
BC = ["built_1st", "built_retry", "Empty", "Singular", "Thin", "Undecided", "refused_margin", "forced_undec", "refused_release", "memo_skip"]
problems = ["pop_014", "pop_009", "pop_021", "rand_t8_x5_m20_s1", "masses4_N3"]
variants = [("base", 0), ("combo1", 0), ("combo1", 1)]
rows = {}
for p in problems:
    for v, d in variants:
        L = open(f"{D}/{p}__{v}.d{d}.out").read().split("\n")[0]
        rows[(p, v, d)] = json.loads(L)
hdr = "| counter | " + " | ".join(f"{p} {v}{'+fix' if d else ''}" for p in problems for v, d in variants) + " |"
sep = "|---|" + "--:|" * (len(problems) * len(variants))
print(hdr)
print(sep)


def line(name, f):
    print(f"| {name} | " + " | ".join(str(f(rows[(p, v, d)])) for p in problems for v, d in variants) + " |")


line("constraints", lambda r: r["constraints"])
line("regions", lambda r: r["regions"])
line("solve ms (one cold solve, counter build)", lambda r: round(r["solve_ms"], 1))
line("LP calls", lambda r: r["lp_calls"])
for i, n in enumerate(X):
    line(n, lambda r, i=i: r["x"][i])
for i, n in enumerate(SC):
    line("exit: " + n, lambda r, i=i: r["sc_n"][i])
for i, n in enumerate(BC):
    line("build: " + n, lambda r, i=i: r["b_n"][0][i] + r["b_n"][1][i])
line("walk_n (walks, 3 slots)", lambda r: r["walk_n"])
line("walk_ns total ms", lambda r: round(sum(r["walk_ns"]) / 1e6, 1))
ws = lambda r: ast.literal_eval(r["walk_stats"].replace("[", "[").replace("]", "]")) if isinstance(r["walk_stats"], str) else r["walk_stats"]
line("walk_stats (silent, budget, cycle, probe refused, cap, cheb fail, ...)", lambda r: ws(r)[:6])
line("r1 total ns (class 0) ms", lambda r: round(r["r1"][0][0] / 1e6, 1))
line("resolve_fallbacks", lambda r: r["resolve_fallbacks"])
line("undecided sets", lambda r: r["undecided"])
print()
print("shares of one solve (ns): search = sum of split_ns kind 0, build = kind 1")
for p in problems:
    for v, d in variants:
        r = rows[(p, v, d)]
        try:
            sn = r["split_ns"]
            sn = ast.literal_eval(sn) if isinstance(sn, str) else sn
            s = sum(sn[0]) / 1e6
            b = sum(sn[1]) / 1e6
            print(f"{p} {v}{'+fix' if d else ''}: search {s:.1f} ms, build {b:.1f} ms, solve {r['solve_ms']:.1f} ms")
        except Exception as e:
            print(p, v, d, "split?", e)
