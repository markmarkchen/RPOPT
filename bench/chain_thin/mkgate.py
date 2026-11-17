"""mkgate.py <label>...: gate manifest (stdout): the 163 gate programs (../sat_fast/manifest_gate.txt) and the 50 walk-scale variants (../walk_fix/manifest_step1.txt)
for each label (main, or MPLCP_CHAIN_THIN bits)."""
import os, sys

here = os.path.dirname(os.path.abspath(__file__))
rows = []
for lab in sys.argv[1:]:
    for l in open(os.path.join(here, '..', 'sat_fast', 'manifest_gate.txt')):
        if l.strip():
            n, p = l.split()
            rows.append(f'hash {lab} {n} {p}')
    for l in open(os.path.join(here, '..', 'walk_fix', 'manifest_step1.txt')):
        if l.strip():
            f, v = l.split()
            rows.append(f'ws {lab} {f[:-5]} {f} {v}')
print('\n'.join(rows))
