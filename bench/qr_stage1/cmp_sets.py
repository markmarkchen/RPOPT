import sys, os, re, glob, filecmp
# usage: cmp_sets.py <outdir> ; compares main and q1 outputs of region_hash (sets_task) and walk_scale (ws_task)
D = sys.argv[1]
def norm(t):
    t = re.sub(r'solve_s [0-9.]+', 'solve_s X', t)
    t = re.sub(r'rss_peak_mb [0-9]+', 'rss_peak_mb X', t)
    t = re.sub(r'peak_parent_mb [0-9]+', 'peak_parent_mb X', t)
    t = re.sub(r'[0-9.]+ ms', 'X ms', t)
    t = re.sub(r'ms [0-9.]+', 'ms X', t)
    t = re.sub(r'retry_ms=[0-9.]+', 'retry_ms=X', t)
    return t
def hashline(t):
    m = re.search(r'regions (\d+) facet_rows (\d+) hash (\w+) sets (\w+)', t)
    return m.groups() if m else None
for kind, ext in (('out_sets', 'out'), ('out_ws', 'res')):
    names = sorted(os.path.basename(f)[:-len(ext) - 1] for f in glob.glob('%s/%s/main/*.%s' % (D, kind, ext)))
    same_hash = same_out = same_sets = missing = diff = 0
    bad = []
    for n in names:
        a = '%s/%s/main/%s' % (D, kind, n)
        b = '%s/%s/q1/%s' % (D, kind, n)
        if not os.path.exists(b + '.' + ext):
            missing += 1
            continue
        ta, tb = open(a + '.' + ext).read(), open(b + '.' + ext).read()
        sa, sb = a + '.sets', b + '.sets'
        ok_sets = os.path.exists(sa) and os.path.exists(sb) and filecmp.cmp(sa, sb, shallow=False)
        ok_out = norm(ta) == norm(tb)
        ok_hash = (hashline(ta) == hashline(tb)) if kind == 'out_sets' else True
        same_sets += ok_sets
        same_out += ok_out
        same_hash += ok_hash
        if not (ok_sets and ok_out and ok_hash):
            diff += 1
            bad.append((n, ok_hash, ok_sets, ok_out))
    print('%s: compared %d, missing q1 %d, hash identical %d, sets files identical %d, normalized output identical %d, with a difference %d'
          % (kind, len(names) - missing, missing, same_hash, same_sets, same_out, diff))
    for b in bad:
        print('  DIFF', b)
