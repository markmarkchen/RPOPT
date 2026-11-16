import sys, glob, os

# usage: gate_diff.py <old_dir> <new_dir> <list> [diff_out_dir]
# compares <name>.sets of the two runs; writes <diff_out_dir>/<name>.gained.txt and .lost.txt for every differing problem
old, new, lst = sys.argv[1:4]
outd = sys.argv[4] if len(sys.argv) > 4 else None
if outd:
    os.makedirs(outd, exist_ok=True)


def sets(p):
    return [l for l in open(p).read().split('\n') if l]


names = [l.split()[0] for l in open(lst) if l.strip()]
same = diff = missing = 0
print('| problem | old regions | new regions | gained | lost |')
print('|---|---|---|---|---|')
for n in names:
    po, pn = old + '/' + n + '.sets', new + '/' + n + '.sets'
    if not (os.path.exists(po) and os.path.exists(pn)):
        missing += 1
        print('| %s | missing | missing | | |' % n)
        continue
    so, sn = sets(po), sets(pn)
    go, lo = set(sn) - set(so), set(so) - set(sn)
    if so == sn:
        same += 1
        continue
    diff += 1
    print('| %s | %d | %d | %d | %d |' % (n, len(so), len(sn), len(go), len(lo)))
    if outd:
        open('%s/%s.gained.txt' % (outd, n), 'w').write(''.join(x + '\n' for x in sorted(go)))
        open('%s/%s.lost.txt' % (outd, n), 'w').write(''.join(x + '\n' for x in sorted(lo)))
print('\nidentical: %d, differing: %d, missing: %d' % (same, diff, missing))
