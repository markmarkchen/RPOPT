#!/usr/bin/env python3
# mkman.py: writes manifest_det.txt ("name path": the 163 gate problems of bench/sat_fast/manifest_gate.txt; a path in the deleted tree ~/rpopt/sf/src is taken from
# ~/rpopt/pd/src/bench/...) and manifest_ws.txt ("name file variant": the 50 walk-scale variants of bench/walk_fix/manifest_step1.txt).
import os, re
here = os.path.dirname(os.path.abspath(__file__))
rows = []
for l in open(os.path.join(here, '..', 'sat_fast', 'manifest_gate.txt')):
    n, p = l.split()
    m = re.match(r'/home/hsuhsing/rpopt/sf/src/(bench/.*)', p)
    if m:
        p = '/home/hsuhsing/rpopt/pd/src/' + m.group(1)
    rows.append(f'{n} {p}')
open(os.path.join(here, 'manifest_det.txt'), 'w').write('\n'.join(rows) + '\n')
ws = [l.split() for l in open(os.path.join(here, '..', 'walk_fix', 'manifest_step1.txt'))]
tag = lambda f, v: f[:-5] + '.' + re.sub(r'[: =/]', '_', v)
open(os.path.join(here, 'manifest_ws.txt'), 'w').write('\n'.join(f'{tag(f, v)} {f} {v}' for f, v in ws) + '\n')
print(len(rows), len(ws))
