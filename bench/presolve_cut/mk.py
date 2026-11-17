#!/usr/bin/env python3
# mk.py (run from ppopt_rs/): writes the manifests of the presolve-cut gates from bench/presolve_default2/ (same problems, tags B1 = main 0dc28b94, C1 = cut).
#   m_h_mplcp.txt  "<tag> mplcp <name> <path>"            163 problems, tags B1 C1
#   m_hp.txt       "<alg> <name> <path> C1 B1"            the six other solvers on the 60 problems
#   m_ws.txt       "<tag> <name> <file> <variant>"        the 50 walk variants
#   m_dp.txt       "<tag> <name> <path>"                  dp on di_N8, di_N10, di_N12
#   m_cost.txt     "<tree B|C> <name> <path>"             presolve_cost on the 163 programs
#   m_time.txt     "<problem> <alt> <reps|auto> <entries> <path>", entries B:1 (main), B:1#2 (A/A), C:1 (cut)
d = 'bench/presolve_default2/'
o = 'bench/presolve_cut/'


def rd(f):
    return [l.split() for l in open(d + f) if l.strip()]


def out(f, ls):
    open(o + f, 'w').write('\n'.join(' '.join(x) for x in ls) + '\n')


det = [l[1:] for l in rd('m_h_mplcp.txt') if l[0] == 'N1']
out('m_h_mplcp.txt', [[t] + x for t in ('B1', 'C1') for x in det])
out('m_hp.txt', [l[:3] + ['C1', 'B1'] for l in rd('m_hp.txt') if l[3:] == ['N1', 'N0']])
ws = [l[1:] for l in rd('m_ws.txt') if l[0] == 'N1']
out('m_ws.txt', [[t] + x for t in ('B1', 'C1') for x in ws])
dp = [l[1:] for l in rd('m_dp.txt') if l[0] == 'N1']
out('m_dp.txt', [[t] + x for t in ('B1', 'C1') for x in dp])
out('m_cost.txt', [[t] + l[1:] for t in 'BC' for l in rd('m_cost.txt') if l[0] == 'N'])
M = {'m:1,m:1#2': 'B:1,B:1#2', 'm:1,m:0': 'B:1,C:1', 'm:1,m:1#2,m:0': 'B:1,B:1#2,C:1'}
out('m_time.txt', [l[:3] + [M[l[3]]] + l[4:] for l in rd('m_time.txt')])
