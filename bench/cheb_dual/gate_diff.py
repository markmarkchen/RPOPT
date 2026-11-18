"""Compare the region sets and region_hash lines of two gate runs.

usage: gate_diff.py <old_dir> <new_dir> <list> [ext]
  <list>: lines starting with the run name (the .sets/.out stem). ext: 'out' (default; the region_hash line) or 'res' (walk_scale).
Prints one row per differing problem and the totals; exit code 1 on any difference or missing file.
"""
import os
import re
import sys

old, new, lst = sys.argv[1:4]
ext = sys.argv[4] if len(sys.argv) > 4 else 'out'


def sets(p):
    return sorted(l for l in open(p).read().split('\n') if l)


def hashes(p):
    # the region_hash line: regions, hash, sets (solve_s, rss and counters differ run to run and are dropped)
    t = open(p).read()
    return [(m.group(1), m.group(2), m.group(3)) for m in re.finditer(r'regions (\d+) .*?hash ([0-9a-f]{16}) sets ([0-9a-f]{16})', t)]


names = []
for l in open(lst):
    if not l.strip():
        continue
    f = l.split()
    if ext == 'res':
        tag = re.sub(r'[: =/]', '_', f[1])
        names.append(os.path.basename(f[0])[:-5] + '.' + tag)
    else:
        names.append(f[0])
same = diff = missing = 0
for n in names:
    po, pn = os.path.join(old, n + '.sets'), os.path.join(new, n + '.sets')
    ho, hn = os.path.join(old, n + '.' + ext), os.path.join(new, n + '.' + ext)
    if not all(os.path.exists(p) for p in (po, pn, ho, hn)):
        missing += 1
        print('MISSING', n)
        continue
    so, sn = sets(po), sets(pn)
    ok = so == sn
    if ext == 'out':
        ok = ok and hashes(ho) == hashes(hn)
    if ok:
        same += 1
    else:
        diff += 1
        print('DIFF', n, 'regions', len(so), len(sn), 'gained', len(set(sn) - set(so)), 'lost', len(set(so) - set(sn)))
print('identical: %d, differing: %d, missing: %d' % (same, diff, missing))
sys.exit(1 if diff or missing else 0)
