import sys, glob, os, re, collections
# usage: an_sv.py <out_sv dir>   subdirs main and on: <name>__<variant>.res and .diff (against main's base solve)
D = sys.argv[1]


def res(f):
    if not os.path.exists(f):
        return None
    t = open(f).read()
    m = re.search(r'RESULT (\S+) (\S+) base (\d+) sets (\d+) lost (\d+) gained (\d+) lost_qp_genuine (\d+) gained_qp_genuine (\d+) solve_s ([0-9.]+)', t)
    if not m:
        return None
    return dict(lost=int(m[5]), gained=int(m[6]), lg=int(m[7]), gg=int(m[8]), t=float(m[9]))


fam = collections.defaultdict(lambda: collections.Counter())
rows = []
for f in sorted(glob.glob(D + '/main/*.res')):
    b = os.path.basename(f)[:-4]
    p, v = b.split('__', 1)
    if v == 'base':
        continue
    fm = v.split('_')[0]
    a, o = res(f), res(D + '/on/' + b + '.res')
    if a is None or o is None:
        fam[fm]['missing'] += 1
        continue
    da = open(D + '/main/' + b + '.diff').read() if os.path.exists(D + '/main/' + b + '.diff') else ''
    do = open(D + '/on/' + b + '.diff').read() if os.path.exists(D + '/on/' + b + '.diff') else ''
    fa, fo = a['lost'] + a['gained'], o['lost'] + o['gained']
    ga, go = a['lg'] + a['gg'], o['lg'] + o['gg']
    if da == do:
        k = 'identical'
    elif fo < fa or (fo == fa and go < ga):
        k = 'improved'
    elif fo > fa or go > ga:
        k = 'worse'
    else:
        k = 'different'
    fam[fm][k] += 1
    fam[fm]['n'] += 1
    if k != 'identical':
        rows.append((p, v, k, 'main lost %d gained %d genuine %d/%d' % (a['lost'], a['gained'], a['lg'], a['gg']), 'on lost %d gained %d genuine %d/%d' % (o['lost'], o['gained'], o['lg'], o['gg'])))
print('| family | variants | identical | improved | worse | different | missing |')
print('|---|---|---|---|---|---|---|')
for fm, c in sorted(fam.items()):
    print('| %s | %d | %d | %d | %d | %d | %d |' % (fm, c['n'], c['identical'], c['improved'], c['worse'], c['different'], c['missing']))
tot = collections.Counter()
for c in fam.values():
    tot.update(c)
print('| all | %d | %d | %d | %d | %d | %d |' % (tot['n'], tot['identical'], tot['improved'], tot['worse'], tot['different'], tot['missing']))
print()
for r in rows:
    print(*r)
