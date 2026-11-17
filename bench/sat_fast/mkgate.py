"""Builds manifest_gate_all.txt: 163 problems (manifest_gate.txt) and the 50 walk-scale variants (../walk_fix/manifest_step1.txt),
each for SATFAST 0 and 1 and RPOPT_DEP_ROWS 0 and 1."""
import os

here = os.path.dirname(os.path.abspath(__file__))
rows = []
for dep in (0, 1):
    for sf in (0, 1):
        for l in open(os.path.join(here, 'manifest_gate.txt')):
            n, p = l.split()
            rows.append(f'hash {sf} {dep} {n} {p}')
        for l in open(os.path.join(here, '..', 'walk_fix', 'manifest_step1.txt')):
            f, v = l.split()
            rows.append(f'ws {sf} {dep} {f[:-5]} {f} {v}')
open(os.path.join(here, 'manifest_gate_all.txt'), 'w').write('\n'.join(rows) + '\n')
print(len(rows))
