import sys, glob, os, collections
# usage: an_ws.py <out_ws dir>   subdirs main and on: <name>.<variant>.sets (walk_scale); the reference of every variant is main's base solve of the same problem
D = sys.argv[1]


def sets(f):
    if not os.path.exists(f):
        return None
    return set(l for l in open(f).read().split('\n') if l)


fam = collections.defaultdict(collections.Counter)
rows = []
for f in sorted(glob.glob(D + '/main/*.sets')):
    b = os.path.basename(f)[:-5]
    name, v = b.split('.', 1)
    fm = 'row' if v.startswith('row') else ('theta' if v.startswith('theta') else v.split('_')[0])
    sm = sets(f)
    so = sets(D + '/on/' + b + '.sets')
    base = sets(D + '/main/' + name + '.base.sets')
    if so is None or base is None:
        fam[fm]['missing'] += 1
        continue
    dm, do = len(sm ^ base), len(so ^ base)
    if sm == so:
        k = 'identical'
    elif do < dm:
        k = 'improved'
    elif do > dm:
        k = 'worse'
    else:
        k = 'different'
    fam[fm][k] += 1
    fam[fm]['n'] += 1
    if k != 'identical':
        rows.append((name, v, k, 'main differs from base by %d sets' % dm, 'on by %d' % do, 'on lost %d gained %d against main' % (len(sm - so), len(so - sm))))
print('| family | variants | identical | improved | worse | different | missing |')
print('|---|---|---|---|---|---|---|')
tot = collections.Counter()
for fm, c in sorted(fam.items()):
    print('| %s | %d | %d | %d | %d | %d | %d |' % (fm, c['n'], c['identical'], c['improved'], c['worse'], c['different'], c['missing']))
    tot.update(c)
print('| all | %d | %d | %d | %d | %d | %d |' % (tot['n'], tot['identical'], tot['improved'], tot['worse'], tot['different'], tot['missing']))
print()
for r in rows:
    print(*r)
