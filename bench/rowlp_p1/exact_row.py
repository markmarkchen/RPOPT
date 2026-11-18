#!/usr/bin/env python3
"""exact_row.py <dump.jsonl>...: rechecks the row LPs captured by MPLCP_ROWLP_DUMP (verify mode, verdicts that differ between two decided LPs).
For each: does row p bind somewhere on P = {x : E x <= f} (the full live rows)? CPLEX maximises E_p x over P with the tightest tolerances (1e-9), then the answer is
evaluated in exact rational arithmetic (fractions): the primal value z = E_p x* and the largest violation of x* over the rows, the dual value zbar = y f and the dual
residual E^T y - E_p, so that the true optimum lies in [z - viol_scale, zbar + resid_scale]. The margin f_p - z (>= 0 when p never binds) is compared with the
tolerance of the row test, 1e-9 (1 + |f_p|). Run with the conda environment cplex_py310 (batch job)."""
import json, sys
from fractions import Fraction as Fr
import cplex

def solve(E, f, p):
    c = cplex.Cplex()
    c.set_results_stream(None); c.set_log_stream(None); c.set_warning_stream(None); c.set_error_stream(None)
    n = len(E[0])
    c.variables.add(obj=E[p], lb=[-cplex.infinity] * n, ub=[cplex.infinity] * n)
    c.objective.set_sense(c.objective.sense.maximize)
    c.linear_constraints.add(lin_expr=[cplex.SparsePair(list(range(n)), E[i]) for i in range(len(E))], senses="L" * len(E), rhs=f)
    c.parameters.simplex.tolerances.feasibility.set(1e-9)
    c.parameters.simplex.tolerances.optimality.set(1e-9)
    c.parameters.lpmethod.set(c.parameters.lpmethod.values.dual)
    c.solve()
    return c, c.solution.get_status_string()

for path in sys.argv[1:]:
    for k, line in enumerate(open(path)):
        d = json.loads(line)
        E, f, p = d["e"], d["f"], d["row"]
        rem = set(d["removed"])
        out = {"file": path.split("/")[-1], "n": k, "row": p, "configured_binds": d["configured_binds"], "full_binds": d["full_binds"], "rows": len(E), "removed": len(rem)}
        for tag, idx in (("full", list(range(len(E)))), ("reduced", [i for i in range(len(E)) if i not in rem or i == p])):
            Er, fr = [E[i] for i in idx], [f[i] for i in idx]
            pr = idx.index(p)
            c, st = solve(Er, fr, pr)
            out[tag + "_status"] = st
            if "optimal" not in st.lower():
                continue
            x, y = c.solution.get_values(), c.solution.get_dual_values()
            X = [Fr(v) for v in x]
            Y = [Fr(v) for v in y]
            z = sum(Fr(Er[pr][j]) * X[j] for j in range(len(X)))
            viol = max(sum(Fr(Er[i][j]) * X[j] for j in range(len(X))) - Fr(fr[i]) for i in range(len(Er)))
            zbar = sum(Y[i] * Fr(fr[i]) for i in range(len(Er)))
            resid = max(abs(sum(Y[i] * Fr(Er[i][j]) for i in range(len(Er))) - Fr(Er[pr][j])) for j in range(len(X)))
            out[tag] = {"margin_primal": float(Fr(fr[pr]) - z), "margin_dual": float(Fr(fr[pr]) - zbar), "max_row_violation": float(viol), "dual_residual": float(resid),
                        "tol": 1e-9 * (1 + abs(fr[pr]))}
        print(json.dumps(out))
