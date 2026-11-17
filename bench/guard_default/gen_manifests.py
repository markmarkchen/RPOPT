"""Writes gate_manifest.txt and time_manifest.txt (guard-default: the default of the box-chain guard fraction goes from 0.2 to infinity)."""
P = ['masses4_N3', 'masses5_N3', 'masses4_N4', 'masses4_N5', 'masses5_N4']  # the five problems where the guard fires at 0.2
S = [('def', 'mplcp', '-'),  # new default (infinity)
     ('g02', 'mplcp', 'RPOPT_GUARD_FRAC=0.2'),  # the old default
     ('deftol', 'mplcp', 'RPOPT_TOL=radius.abs=1e-6'),  # radius_u = 100: chain and shared builder differ in tolerance shape if not aligned
     ('g02tol', 'mplcp', 'RPOPT_GUARD_FRAC=0.2;RPOPT_TOL=radius.abs=1e-6'),
     ('par', 'mplcp_parallel', '-'),  # RAYON_NUM_THREADS=1 (single-threaded tasks): exercises pivot_solve_par and its guard
     ('dr', 'mplcp', 'RPOPT_DEP_ROWS=1'),
     ('dr02', 'mplcp', 'RPOPT_DEP_ROWS=1;RPOPT_GUARD_FRAC=0.2')]
open('gate_manifest.txt', 'w').write(''.join(f"{t} {a} {p} {e}\n" for p in P for t, a, e in S))
T = [f"{k} {p} {alt}" for p in ['masses5_N3', 'masses4_N3'] for alt in range(5) for k in ('ab', 'aa')]
open('time_manifest.txt', 'w').write(''.join(t + "\n" for t in T))
