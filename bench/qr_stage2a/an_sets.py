import sys, os, re, glob
# usage: an_sets.py <out_sets dir>   (subdirs main, off, on of region_hash outputs plus .sets)
D = sys.argv[1]


def line(t):
    m = re.search(r'mplcp regions (\d+) facet_rows (\d+) hash (\w+) sets (\w+)', t)
    return m.groups() if m else None


names = sorted(os.path.basename(f)[:-4] for f in glob.glob(D + '/main/*.out'))
off_same = off_missing = 0
on_same = on_diff = on_missing = 0
rows = []
dif = []
for n in names:
    a = D + '/main/' + n
    ta = open(a + '.out').read()
    ha = line(ta)
    for lab in ('off', 'on'):
        b = D + '/' + lab + '/' + n
        if not os.path.exists(b + '.out'):
            if lab == 'off':
                off_missing += 1
            else:
                on_missing += 1
            continue
        tb = open(b + '.out').read()
        hb = line(tb)
        if lab == 'off':
            same = ha == hb and os.path.exists(a + '.sets') and open(a + '.sets').read() == open(b + '.sets').read()
            off_same += same
            if not same:
                rows.append(('OFF-DIFF', n, ha, hb))
        else:
            sa = set(open(a + '.sets').read().split('\n'))
            sb = set(open(b + '.sets').read().split('\n'))
            sa.discard('')
            sb.discard('')
            if sa == sb:
                on_same += 1
            else:
                on_diff += 1
                dif.append(n)
                rows.append(('ON', n, len(sa), len(sb), len(sa - sb), len(sb - sa), ha[2] == hb[2]))
print('switch off against main: compared %d, hash+sets identical %d, missing %d' % (len(names) - off_missing, off_same, off_missing))
print('switch on against main: compared %d, sorted sets identical %d, differ %d, missing %d' % (len(names) - on_missing, on_same, on_diff, on_missing))
for r in rows:
    print(r)
open(D + '/dif_problems.txt', 'w').write('\n'.join(dif) + ('\n' if dif else ''))
