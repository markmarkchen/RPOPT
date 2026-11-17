import csv, collections, statistics as st
D = '/tmp/bbraw/dump/'


def load(p):
    return list(csv.DictReader(open(p), delimiter='\t'))


OUT = {0: 'built', 1: 'empty', 2: 'thin', 3: 'undecided', 4: 'singular'}
for prob, solve in [('masses4_N3', 1.83), ('masses4_N4', 16.38), ('masses5_N3', 7.13)]:
    ev = load(D + prob + '__mplcp.events.tsv'); cd = load(D + prob + '__mplcp.cands.tsv'); wv = load(D + prob + '__comb.events.tsv')
    out = {int(c['attempt']): int(c['outcome']) for c in cd}
    print('##', prob)
    ph = collections.Counter()
    for e in ev:
        if int(e['site']) in (1, 2):
            p = int(e['piv'])
            b = '<=100' if p <= 100 else '101-500' if p <= 500 else '501-2000' if p <= 2000 else '2001-5000' if p <= 5000 else '>5000'
            ph[b] += 1
    print(' mplcp build LP pivot histogram:', dict(ph))
    cls = collections.defaultdict(lambda: [0, 0])
    for e in ev:
        if int(e['site']) in (1, 2) and int(e['ns']) >= 1_000_000:
            k = ('warm' if int(e['warm']) else 'cold', OUT[out[int(e['attempt'])]], 'undecided' if int(e['status']) == 2 else 'noresult' if e['radius'] == 'nan' else 'ok')
            cls[k][0] += 1
            cls[k][1] += int(e['ns'])
    for k, v in sorted(cls.items(), key=lambda x: -x[1][1]):
        print(f'  slow LP (>=1ms) {k}: n={v[0]} time {v[1]/1e9:.3f}s ({v[1]/1e9/solve:.1%} of solve)')
    wc = collections.defaultdict(lambda: [0, 0])
    for e in wv:
        if int(e['ns']) >= 1_000_000:
            k = ('warm' if int(e['warm']) else 'cold', 'undecided' if int(e['status']) == 2 else 'nores' if e['radius'] == 'nan' else 'ok')
            wc[k][0] += 1
            wc[k][1] += int(e['ns'])
    print(' winner slow LPs:', {k: (v[0], round(v[1] / 1e9, 3)) for k, v in wc.items()})
