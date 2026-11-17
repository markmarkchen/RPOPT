#!/usr/bin/env python3
# mk.py (run from ppopt_rs/): writes the manifests of the presolve-default-2 gates from bench/presolve_default/ (names, paths, the 60 programs with removals).
#   m_h_mplcp.txt  "<tag> mplcp <name> <path>"             tags M0 O1 N1 N0, the 163 problems
#   m_hp.txt       "<alg> <name> <path> <tagA> <tagB>"     the six other solvers on the 60 problems: N1+N0 and O1+M0 in one task each
#   m_ws.txt       "<tag> <name> <file> <variant>"         the 50 walk variants, tags M0 O1 N1 N0
#   m_dp.txt       "<tag> <name> <path>"                   dp on di_N8, di_N10, di_N12, tags N1 N0
#   m_cost.txt     "<tree> <name> <path>"                  presolve_cost of O and N on the 163 programs
import os
b = 'bench/presolve_default/'
o = 'bench/presolve_default2/'
det = [l.split() for l in open(b + 'manifest_det.txt')]
TAGS = ['M0', 'O1', 'N1', 'N0']
with open(o + 'm_h_mplcp.txt', 'w') as f:
    for t in TAGS:
        for n, p in det:
            f.write(f'{t} mplcp {n} {p}\n')
hp = [l.split() for l in open(b + 'manifest_hashp.txt')]
with open(o + 'm_hp.txt', 'w') as f:
    for a, n, p in hp:
        f.write(f'{a} {n} {p} N1 N0\n')
        f.write(f'{a} {n} {p} O1 M0\n')
ws = [l.split() for l in open(b + 'manifest_ws.txt')]
with open(o + 'm_ws.txt', 'w') as f:
    for t in TAGS:
        for n, fl, v in ws:
            f.write(f'{t} {n} {fl} {v}\n')
d = dict(det)
with open(o + 'm_dp.txt', 'w') as f:
    for n in ['di_N8', 'di_N10', 'di_N12']:
        for t in ['N1', 'N0']:
            f.write(f'{t} {n} {d[n]}\n')
with open(o + 'm_cost.txt', 'w') as f:
    for t in 'ON':
        for n, p in det:
            f.write(f'{t} {n} {p}\n')
print(len(det), len(hp), len(ws))
