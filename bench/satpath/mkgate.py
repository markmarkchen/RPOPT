"""Builds manifest_gate.txt: the 163 gate programs (../sat_fast/manifest_gate.txt) and the 50 walk-scale variants (../walk_fix/manifest_step1.txt) for MPLCP_SATPATH 0, 1 and 2."""
import os

here = os.path.dirname(os.path.abspath(__file__))
rows = []
for mode in (0, 1, 2):
    for l in open(os.path.join(here, '..', 'sat_fast', 'manifest_gate.txt')):
        if l.strip():
            n, p = l.split()
            rows.append(f'hash {mode} {n} {p}')
    for l in open(os.path.join(here, '..', 'walk_fix', 'manifest_step1.txt')):
        if l.strip():
            f, v = l.split()
            rows.append(f'ws {mode} {f[:-5]} {f} {v}')
open(os.path.join(here, 'manifest_gate.txt'), 'w').write('\n'.join(rows) + '\n')
print(len(rows))
