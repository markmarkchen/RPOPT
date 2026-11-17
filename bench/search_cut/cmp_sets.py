#!/usr/bin/env python3
"""cmp_sets.py <dirA> <dirB> [--ws]

Compares two output directories of sets_task.sh (region_hash mplcp: one <name>.out and one <name>.sets per problem) or, with --ws, of ws_task.sh (walk_scale:
<name>.<variant>.res and .sets). A problem is identical when the region count, the facet-row count, the region hash and the hash of the sorted sets agree
(the fields before solve_s) and the .sets files are byte-identical. Prints one line per differing problem and the totals.
"""
import glob, os, re, sys

def key_of(path, ws):
    txt = open(path, errors='replace').read()
    if ws:
        # the whole result file without the solve time
        return re.sub(r' solve_s [0-9.]+', '', txt)
    m = re.search(r'^(\S+) mplcp regions (\d+) facet_rows (\d+) hash (\w+) sets (\w+)', txt, re.M)
    return ' '.join(m.groups()) if m else None

def main():
    a, b = sys.argv[1], sys.argv[2]
    ws = '--ws' in sys.argv
    ext = '.res' if ws else '.out'
    names = sorted(os.path.basename(p)[:-len(ext)] for p in glob.glob(os.path.join(a, '*' + ext)))
    same = diff = missing = 0
    for n in names:
        pa, pb = os.path.join(a, n + ext), os.path.join(b, n + ext)
        if not os.path.exists(pb):
            missing += 1
            print('MISSING', n)
            continue
        ka, kb = key_of(pa, ws), key_of(pb, ws)
        sa, sb = os.path.join(a, n + '.sets'), os.path.join(b, n + '.sets')
        sets_same = (not os.path.exists(sa) and not os.path.exists(sb)) or (os.path.exists(sa) and os.path.exists(sb) and open(sa, 'rb').read() == open(sb, 'rb').read())
        if ka is not None and ka == kb and sets_same:
            same += 1
        else:
            diff += 1
            print('DIFF', n, '|', ka, '|', kb, '| sets identical:', sets_same)
    print(f'identical {same}  different {diff}  missing {missing}  of {len(names)}')

if __name__ == '__main__':
    main()
