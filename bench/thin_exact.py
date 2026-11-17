#!/usr/bin/env python3
"""Exact recheck of the sets that examples/thin_check.rs analysed (tasks #127, #89).

  thin_exact.py <name>.prog <name>.jsonl > <name>.exact.jsonl

The program data are the processed program's doubles (hex bit patterns), read as exact rationals. For each set of the jsonl (full numbering, equalities first):
  * the KKT region is recomputed in exact rational arithmetic (no rounding in the law, the multipliers or the inactive-constraint rows):
        lambda(theta) = L theta + l,  L = -S^-1 (F_A + A Q^-1 H_A), l = -S^-1 (b_A + A Q^-1 c_A),  S = A_A Q^-1 A_A'
        rows:  -L_i theta <= l_i (inequality multipliers),  -(A Q^-1 H_j + F_j + sum_i M_ij L_i) theta <= b_j + A Q^-1 c_j + sum_i M_ij l_i (inactive j),  A_t theta <= b_t
  * exact LICQ: the rank of A_A and whether S is singular;
  * the Chebyshev radius max r s.t. e_i theta + |e_i| r <= f_i with the row norms |e_i| taken at 60 digits. The LP is solved by an exact two-phase revised simplex on its dual (Bland's rule, rational arithmetic),
    and `certified` says that the primal point it returns satisfies every row and attains the dual value.
"""
import json
import struct
import sys
from decimal import Decimal, getcontext
from fractions import Fraction


getcontext().prec = 60


def fr(bits):
    return Fraction(struct.unpack('<d', struct.pack('<Q', int(bits, 16)))[0])


def read_prog(path):
    d = {}
    for line in open(path):
        t = line.split()
        if t[0] == 'eq':
            d['eq'] = [int(x) for x in t[1:]]
            continue
        r, c = int(t[1]), int(t[2])
        v = [fr(x) for x in t[3:]]
        d[t[0]] = [v[i * c:(i + 1) * c] for i in range(r)]
    return d


def mat_inv(M):
    n = len(M)
    A = [row[:] + [Fraction(int(i == j)) for j in range(n)] for i, row in enumerate(M)]
    for c in range(n):
        p = next((r for r in range(c, n) if A[r][c] != 0), None)
        if p is None:
            return None
        A[c], A[p] = A[p], A[c]
        pv = A[c][c]
        A[c] = [x / pv for x in A[c]]
        for r in range(n):
            if r != c and A[r][c] != 0:
                f = A[r][c]
                A[r] = [x - f * y for x, y in zip(A[r], A[c])]
    return [row[n:] for row in A]


def rank_exact(M):
    A = [r[:] for r in M]
    rk = 0
    ncol = len(A[0]) if A else 0
    for c in range(ncol):
        p = next((r for r in range(rk, len(A)) if A[r][c] != 0), None)
        if p is None:
            continue
        A[rk], A[p] = A[p], A[rk]
        for r in range(rk + 1, len(A)):
            if A[r][c] != 0:
                f = A[r][c] / A[rk][c]
                A[r] = [x - f * y for x, y in zip(A[r], A[rk])]
        rk += 1
    return rk


def mm(A, B):
    Bt = list(zip(*B))
    return [[sum(a * b for a, b in zip(r, c)) for c in Bt] for r in A]


def solve_exact(B, rhs):
    n = len(B)
    A = [B[i][:] + [rhs[i]] for i in range(n)]
    for c in range(n):
        p = next((r for r in range(c, n) if A[r][c] != 0), None)
        if p is None:
            return None
        A[c], A[p] = A[p], A[c]
        pv = A[c][c]
        A[c] = [x / pv for x in A[c]]
        for r in range(n):
            if r != c and A[r][c] != 0:
                f = A[r][c]
                A[r] = [x - f * y for x, y in zip(A[r], A[c])]
    return [A[i][n] for i in range(n)]


def region_rows(P, aset, neq):
    A, b, c, H, Q, F, At, bt = (P[k] for k in ('A', 'b', 'c', 'H', 'Q', 'F', 'At', 'bt'))
    nt = len(F[0])
    m = len(A)
    Qi = mat_inv(Q)
    AQi = mm(A, Qi)  # m x nx
    M_A = [[sum(AQi[i][r] * A[j][r] for r in range(len(Qi))) for j in aset] for i in range(m)]  # M[i, a]
    AQiH = mm(AQi, H)
    AQic = [sum(AQi[i][r] * c[r][0] for r in range(len(Qi))) for i in range(m)]
    k = len(aset)
    S = [[M_A[i][jj] for jj in range(k)] for i in aset]
    Si = mat_inv(S)
    if Si is None:
        return None
    rhsL = [[-(F[i][t] + AQiH[i][t]) for t in range(nt)] for i in aset]
    rhsl = [-(b[i][0] + AQic[i]) for i in aset]
    L = mm(Si, rhsL)
    l = [sum(Si[i][j] * rhsl[j] for j in range(k)) for i in range(k)]
    E, f = [], []
    for ii in range(neq, k):
        E.append([-x for x in L[ii]])
        f.append(l[ii])
    aset_s = set(aset)
    for j in range(m):
        if j in aset_s:
            continue
        Mj = [M_A[j][ii] for ii in range(k)]  # M[j, a_ii] (symmetric)
        row = [-(AQiH[j][t] + F[j][t] + sum(Mj[ii] * L[ii][t] for ii in range(k))) for t in range(nt)]
        E.append(row)
        f.append(b[j][0] + AQic[j] + sum(Mj[ii] * l[ii] for ii in range(k)))
    for i in range(len(At)):
        E.append(At[i][:])
        f.append(bt[i][0])
    return E, f


def dec(fr_):
    return Decimal(fr_.numerator) / Decimal(fr_.denominator)


def rev_simplex(G, g, e_r):
    """min g'lam s.t. G' lam = e_r, lam >= 0, exact two-phase revised simplex with Bland's rule. Returns (value, pi, basis) or None (infeasible)."""
    m, nv = len(G), len(G[0])
    cols = [[G[j][i] for i in range(nv)] for j in range(m)]  # column j of A = G'
    # variables 0..m-1 real, m..m+nv-1 artificial (identity)
    def col(v):
        if v < m:
            return cols[v]
        c = [Fraction(0)] * nv
        c[v - m] = Fraction(1)
        return c

    def run(cost, basis, allow):
        while True:
            B = [col(v) for v in basis]  # list of columns
            Bm = [[B[c][r] for c in range(nv)] for r in range(nv)]
            xb = solve_exact(Bm, e_r)
            Bt = [[Bm[c][r] for c in range(nv)] for r in range(nv)]
            pi = solve_exact(Bt, [cost(v) for v in basis])
            enter = None
            for v in range(m + nv):
                if v in basis or not allow(v):
                    continue
                rc = cost(v) - sum(a * b for a, b in zip(pi, col(v)))
                if rc < 0:
                    enter = v
                    break
            if enter is None:
                return xb, pi, basis
            dcol = solve_exact(Bm, col(enter))
            best, leave = None, None
            for r in range(nv):
                if dcol[r] > 0:
                    ratio = xb[r] / dcol[r]
                elif dcol[r] != 0 and basis[r] >= m:
                    ratio = Fraction(0)  # an artificial at level 0 must leave before it grows
                else:
                    continue
                if best is None or ratio < best or (ratio == best and basis[r] < basis[leave]):
                    best, leave = ratio, r
            if leave is None:
                return None
            basis = basis[:]
            basis[leave] = enter

    basis = [m + i for i in range(nv)]
    r1 = run(lambda v: Fraction(int(v >= m)), basis, lambda v: True)
    xb, pi, basis = r1
    if sum(x for x, v in zip(xb, basis) if v >= m) != 0:
        return None
    r2 = run(lambda v: g[v] if v < m else Fraction(0), basis, lambda v: v < m)
    if r2 is None:
        return 'unbounded'
    xb, pi, basis = r2
    val = sum(g[v] * x for v, x in zip(basis, xb) if v < m)
    return val, pi, basis


def cheb_exact(E, f):
    nt = len(E[0])
    rows, rhs = [], []
    for e, fi in zip(E, f):
        ss = sum(x * x for x in e)
        if ss == 0:
            if fi < 0:
                return dict(status='empty_zero_row')
            continue
        n = Fraction(dec(ss).sqrt())
        rows.append(e + [n])
        rhs.append(fi)
    nv = nt + 1
    e_r = [Fraction(0)] * nt + [Fraction(1)]
    out = rev_simplex(rows, rhs, e_r)
    if out is None:
        return dict(status='dual_infeasible')
    if out == 'unbounded':
        return dict(status='unbounded')
    val, pi, basis = out
    # certificate: pi is primal feasible for every row and attains the dual value
    ok = all(sum(a * b for a, b in zip(rows[i], pi)) <= rhs[i] for i in range(len(rows))) and pi[nt] == val
    return dict(status='certified' if ok else 'check_failed', radius=float(val), radius_frac=str(val)[:80], centre=[float(x) for x in pi[:nt]])


def main():
    P = read_prog(sys.argv[1])
    neq = len(P['eq'])
    for line in open(sys.argv[2]):
        v = json.loads(line)
        aset = v['set']
        aset = P['eq'] + [i for i in aset if i not in P['eq']]
        out = dict(problem=v.get('problem'), set=v['set'])
        A = P['A']
        out['licq_rank_exact'] = rank_exact([A[i][:] for i in aset])
        out['k'] = len(aset)
        rr = region_rows(P, aset, neq)
        if rr is None:
            out['status'] = 'S_singular'
        else:
            out.update(cheb_exact(*rr))
        print(json.dumps(out))


if __name__ == '__main__':
    main()
