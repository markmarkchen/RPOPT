import sys, collections
sys.path.insert(0, '/tmp/d2')
import agg
S = '/tmp/d2/sim/'
EV = ['Ir', 'Dr', 'Dw', 'D1mr', 'D1mw', 'DLmr', 'DLmw', 'Bc', 'Bcm', 'Bi', 'Bim']
pairs = [('pop_021', 'mplcp', 'combinatorial_graph', 1.238), ('pop_017', 'mplcp', 'parametric_daqp', 1.031),
         ('rand_t8_x5_m20_s1', 'mplcp', 'combinatorial_graph', 0.953), ('rand_t10_x5_m20_s1', 'mplcp', 'combinatorial_graph', 1.055)]

def load(n, a):
    tot = {}; fun = {}
    for e in EV:
        t, d = agg.selfsum(S + n + '__' + a + '.' + e + '.txt')
        tot[e] = t; fun[e] = d
    return tot, fun

def cest(t):
    return t['Ir'] + 10 * (t['D1mr'] + t['D1mw']) + 100 * (t['DLmr'] + t['DLmw']) + 10 * t['Bcm'] + 20 * t['Bim']

print('| problem | solver | Ir (M) | data refs (M) | D1 misses (M) | LL misses (M) | cond. branches (M) | cond. mispredicted (M) | indirect mispredicted | est. cycles (M) | est. cycles / Ir |')
print('|:--|:--|--:|--:|--:|--:|--:|--:|--:|--:|--:|')
res = {}
for n, a, b, tr in pairs:
    for alg in (a, b):
        t, f = load(n, alg)
        res[(n, alg)] = (t, f)
        c = cest(t)
        print(f"| {n} | {alg} | {t['Ir']/1e6:,.0f} | {(t['Dr']+t['Dw'])/1e6:,.0f} | {(t['D1mr']+t['D1mw'])/1e6:,.2f} | {(t['DLmr']+t['DLmw'])/1e6:,.3f} | {t['Bc']/1e6:,.0f} | {t['Bcm']/1e6:,.2f} ({100*t['Bcm']/max(1,t['Bc']):.2f}%) | {t['Bim']/1e6:,.3f} | {c/1e6:,.0f} | {c/t['Ir']:.3f} |")
print()
print('| problem | Ir ratio mplcp/winner | est. cycle ratio | measured time ratio (goal status 4) | D1 miss ratio | branch mispredict ratio |')
print('|:--|--:|--:|--:|--:|--:|')
for n, a, b, tr in pairs:
    ta, _ = res[(n, a)]; tb, _ = res[(n, b)]
    print(f"| {n} | {ta['Ir']/tb['Ir']:.3f} | {cest(ta)/cest(tb):.3f} | {tr:.3f} | {(ta['D1mr']+ta['D1mw'])/(tb['D1mr']+tb['D1mw']):.2f} | {(ta['Bcm']+ta['Bim'])/(tb['Bcm']+tb['Bim']):.2f} |")
print()
# where the misses are (mplcp), by group
for n, a, b, tr in pairs:
    print(f'#### {n}: share of D1 misses, LL misses and conditional mispredictions by group\n')
    print('| group | ' + a + ' Ir | D1 miss | LL miss | branch miss | ' + b + ' Ir | D1 miss | LL miss | branch miss |')
    print('|:--|--:|--:|--:|--:|--:|--:|--:|--:|')
    gs = {}
    for alg in (a, b):
        t, f = res[(n, alg)]
        g = collections.defaultdict(lambda: collections.Counter())
        for e in EV:
            for fn, v in f[e].items():
                g[agg.group(fn)][e] += v
        gs[alg] = (t, g)
    keys = sorted(set(gs[a][1]) | set(gs[b][1]), key=lambda k: -gs[a][1][k]['Ir'] - gs[b][1][k]['Ir'])
    def cell(alg, k):
        t, g = gs[alg]
        x = g[k]
        d1 = x['D1mr'] + x['D1mw']; ll = x['DLmr'] + x['DLmw']; br = x['Bcm'] + x['Bim']
        return f"{100*x['Ir']/t['Ir']:.1f}% | {100*d1/max(1,t['D1mr']+t['D1mw']):.1f}% | {100*ll/max(1,t['DLmr']+t['DLmw']):.1f}% | {100*br/max(1,t['Bcm']+t['Bim']):.1f}%"
    for k in keys[:7]:
        print(f'| {k} | {cell(a, k)} | {cell(b, k)} |')
    print()
