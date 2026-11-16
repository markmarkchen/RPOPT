import sys, glob, os

# usage: scale_merge.py <outdir> [basedir]   (basedir: where the <name>.base.sets to compare against live; default outdir)
out = sys.argv[1]
basedir = sys.argv[2] if len(sys.argv) > 2 else out


def sets(p):
    return set(open(p).read().split('\n')) - {''}


KEYS = ['empty_exit', 'budget', 'cycle', 'probe_fail', 'probe_capped', 'facet_lp_fail', 'lemke_none', 'tab_refused', 'lex_infeas', 'tab_refuse', 'tab_rescued', 'resolve_fallbacks', 'lex_infeasible', 'lex_infeasible_rel']
print('| problem | variant | regions | gained | lost | ' + ' | '.join(KEYS) + ' |')
print('|' + '---|' * (5 + len(KEYS)))
for res in sorted(glob.glob(out + '/*.res')):
    base = os.path.basename(res)[:-4]
    name, tag = base.split('.', 1)
    line = [l for l in open(res) if l.startswith('RESULT')][0].split()
    s = sets(out + '/' + base + '.sets')
    b = basedir + '/' + name + '.base.sets'
    if not os.path.exists(b):
        continue
    bs = sets(b)
    kv = dict(zip(line[3::2], line[4::2]))
    print('| %s | %s | %d | %d | %d | %s |' % (name, tag, len(s), len(s - bs), len(bs - s), ' | '.join(kv.get(k, '-') for k in KEYS)))
