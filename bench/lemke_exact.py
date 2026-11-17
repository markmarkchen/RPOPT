#!/usr/bin/env python3
"""Exact recheck of the LPs whose Farkas ray the old acceptance took and the rigorous bound refused (task lemke-regress).

  lemke_exact.py <dump.jsonl> > <out.jsonl>

Input: one LP per line from `lp_core::ltrace` (`LR_DUMP`): rows A z <= b (rows `eq` are equalities), the engine's ray (`y_idx`, `y_val`), the box R it used.
For each LP:
  * `sub_exact`: the rows of the ray's support alone (equalities as they are) are tested for feasibility in exact rational arithmetic (two-phase simplex,
    Bland's rule, doubles read as exact fractions). Infeasible here means the whole system is infeasible, the old verdict was right.
  * `t_max`, `zinf`: otherwise (and always) the whole system is solved in floating point for the deepest point, max t with A z + t <= b on the inequality
    rows (scipy HiGHS); t > 0 means a strictly feasible point exists, `zinf` is its largest coordinate, to be set against the box R.
  * `old_right`: sub_exact says infeasible, or the whole system has no point with t >= -1e-9.
"""
import json
import sys
from fractions import Fraction


def feasible_exact(A, b, eq):
    """Is {A z <= b, A[eq] z = b[eq]} feasible? Phase 1 on z = u - v, rational, Bland."""
    m = len(A)
    n = len(A[0]) if m else 0
    if m == 0:
        return True
    eqs = set(eq)
    ncol = 2 * n + sum(1 for i in range(m) if i not in eqs)
    rows = []
    sl = 0
    for i in range(m):
        r = [Fraction(0)] * ncol
        for k in range(n):
            a = Fraction(A[i][k])
            r[k] = a
            r[n + k] = -a
        if i not in eqs:
            r[2 * n + sl] = Fraction(1)
            sl += 1
        rhs = Fraction(b[i])
        if rhs < 0:
            r = [-x for x in r]
            rhs = -rhs
        rows.append(r + [Fraction(int(j == i)) for j in range(m)] + [rhs])
    # basis: artificials; cost: minimise the sum of artificials
    tot = ncol + m
    basis = [ncol + i for i in range(m)]
    while True:
        # reduced costs of the phase-1 objective: c_j - c_B B^-1 a_j with c = 1 on the artificials
        red = []
        for j in range(tot):
            cj = 1 if j >= ncol else 0
            red.append(cj - sum((1 if basis[i] >= ncol else 0) * rows[i][j] for i in range(m)))
        enter = next((j for j in range(tot) if red[j] < 0 and j not in basis), None)
        if enter is None:
            break
        best = None
        for i in range(m):
            if rows[i][enter] > 0:
                ratio = rows[i][-1] / rows[i][enter]
                if best is None or ratio < best[0] or (ratio == best[0] and basis[i] < basis[best[1]]):
                    best = (ratio, i)
        if best is None:
            break
        i = best[1]
        pv = rows[i][enter]
        rows[i] = [x / pv for x in rows[i]]
        for r in range(m):
            if r != i and rows[r][enter] != 0:
                f = rows[r][enter]
                rows[r] = [x - f * y for x, y in zip(rows[r], rows[i])]
        basis[i] = enter
    obj = sum(rows[i][-1] for i in range(m) if basis[i] >= ncol)
    return obj == 0


def deepest(A, b, eq):
    import numpy as np
    from scipy.optimize import linprog
    A = np.array(A, float)
    b = np.array(b, float)
    m, n = A.shape
    ie = [i for i in range(m) if i not in set(eq)]
    # variables z (free), t; maximise t: A_ineq z + t <= b_ineq, A_eq z = b_eq, t <= 1e6
    c = np.zeros(n + 1)
    c[-1] = -1
    Aub = np.hstack([A[ie], np.ones((len(ie), 1))])
    bub = b[ie]
    Aeq = np.hstack([A[eq], np.zeros((len(eq), 1))]) if eq else None
    beq = b[eq] if eq else None
    res = linprog(c, A_ub=Aub, b_ub=bub, A_eq=Aeq, b_eq=beq, bounds=[(None, None)] * n + [(None, 1e6)], method="highs")
    if res.status != 0:
        return None, None
    return float(res.x[-1]), float(np.abs(res.x[:n]).max())


def main():
    for line in open(sys.argv[1]):
        d = json.loads(line)
        A, b, eq = d["A"], d["b"], d["eq"]
        sup = sorted(set(d["y_idx"]))
        sub_ok = feasible_exact([A[i] for i in sup], [b[i] for i in sup], [sup.index(i) for i in eq if i in sup])
        t, zinf = deepest(A, b, eq)
        tol = 1e-9
        old_right = (not sub_ok) or (t is None) or t < -tol
        out = {"path": d["path"], "n": d["n"], "m": d["m"], "ratio": d["ratio"], "site": d["site"], "sub_exact_feasible": sub_ok,
               "t_max": t, "zinf": zinf, "Rmax": max(d["R"]), "old_right": old_right}
        print(json.dumps(out))


if __name__ == "__main__":
    main()
