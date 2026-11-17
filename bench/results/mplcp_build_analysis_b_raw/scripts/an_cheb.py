import csv, sys, collections, statistics as st
D = '/tmp/bbraw/dump/'
SOLVE = {'masses4_N3': 1.83, 'masses4_N4': 16.38, 'masses5_N3': 7.13}
SITE = {0: 'other', 1: 'build warm', 2: 'build cold', 3: 'neighbour', 4: 'rank-1', 5: 'winner', 8: 'facet walk'}
OUT = {0: 'built', 1: 'empty', 2: 'thin', 3: 'undecided', 4: 'singular'}
THIN = 1e-8


def load(path):
    with open(path) as f:
        return list(csv.DictReader(f, delimiter='\t'))


def q(v, p):
    v = sorted(v)
    return v[int((len(v) - 1) * p)] if v else float('nan')


for prob in ['masses4_N3', 'masses4_N4', 'masses5_N3']:
    ev = load(D + prob + '__mplcp.events.tsv')
    cd = load(D + prob + '__mplcp.cands.tsv')
    wv = load(D + prob + '__comb.events.tsv')
    solve = SOLVE[prob]
    print(f'\n## {prob}: solve {solve} s (mplcp, instrumented run)')
    for e in ev:
        e['attempt'] = int(e['attempt']); e['site'] = int(e['site']); e['warm'] = int(e['warm']); e['ns'] = int(e['ns']); e['piv'] = int(e['piv'])
        e['radius'] = float(e['radius']); e['m'] = int(e['m']); e['status'] = int(e['status']); e['cond'] = float(e['cond'])
    for e in wv:
        e['site'] = int(e['site']); e['warm'] = int(e['warm']); e['ns'] = int(e['ns']); e['piv'] = int(e['piv']); e['radius'] = float(e['radius']); e['status'] = int(e['status']); e['m'] = int(e['m']); e['cond'] = float(e['cond'])
    # A. by site
    print('\nChebyshev LPs by site (mplcp): count, total s, share of solve, mean us, p50 us, p99 us, mean pivots, p50 pivots, undecided share, no-result share, mean rows')
    bysite = collections.defaultdict(list)
    for e in ev:
        bysite[(e['site'], e['warm'])].append(e)
    tot = sum(e['ns'] for e in ev) / 1e9
    for k, v in sorted(bysite.items()):
        ns = [e['ns'] for e in v]
        und = sum(e['status'] == 2 for e in v) / len(v)
        nores = sum(e['radius'] != e['radius'] for e in v) / len(v)
        print(f"  {SITE[k[0]]:11s} {'warm' if k[1] else 'cold'}: n={len(v)} total={sum(ns)/1e9:.3f}s share={sum(ns)/1e9/solve:.1%} mean={st.mean(ns)/1e3:.1f}us p50={q(ns,.5)/1e3:.1f} p99={q(ns,.99)/1e3:.1f} piv mean={st.mean(e['piv'] for e in v):.1f} p50={q([e['piv'] for e in v],.5):.0f} und={und:.1%} nores={nores:.1%} rows={st.mean(e['m'] for e in v):.0f}")
    print(f'  all Chebyshev LPs of mplcp: {tot:.3f} s = {tot/solve:.1%} of solve')
    ws = collections.defaultdict(list)
    for e in wv:
        ws[e['warm']].append(e)
    wtot = sum(e['ns'] for e in wv) / 1e9
    print('winner (combinatorial):')
    for k, v in sorted(ws.items()):
        ns = [e['ns'] for e in v]
        print(f"  {'warm' if k else 'cold'}: n={len(v)} total={sum(ns)/1e9:.3f}s mean={st.mean(ns)/1e3:.1f}us p50={q(ns,.5)/1e3:.1f} p99={q(ns,.99)/1e3:.1f} piv mean={st.mean(e['piv'] for e in v):.1f} p50={q([e['piv'] for e in v],.5):.0f} und={sum(e['status']==2 for e in v)/len(v):.1%} rows={st.mean(e['m'] for e in v):.0f}")
    print(f'  winner total {wtot:.3f} s (solve ~ see capture)')
    # B/C candidates
    ca = {int(c['attempt']): c for c in cd}
    byatt = collections.defaultdict(list)
    for e in ev:
        if e['attempt'] > 0:
            byatt[e['attempt']].append(e)
    hashcount = collections.Counter(c['aset_hash'] for c in cd)
    print(f"\nbuild_region attempts: {len(cd)}; distinct active sets {len(hashcount)}; active sets attempted more than once {sum(1 for v in hashcount.values() if v>1)} (extra attempts {sum(v-1 for v in hashcount.values())})")
    print('by outcome: attempts, warm LPs, cold LPs, Cheb s (share of solve), mean us per attempt, share with a cold LP, mean rows, median cond(E), undecided cold share')
    cls = collections.defaultdict(list)
    for a, c in ca.items():
        cls[int(c['outcome'])].append(a)
    for o, atts in sorted(cls.items()):
        evs = [e for a in atts for e in byatt.get(a, [])]
        w = [e for e in evs if e['warm']]
        cl = [e for e in evs if not e['warm']]
        s = sum(e['ns'] for e in evs) / 1e9
        withcold = sum(1 for a in atts if any(not e['warm'] for e in byatt.get(a, []))) / len(atts)
        conds = [e['cond'] for e in w + cl if e['cond'] == e['cond']]
        und = sum(e['status'] == 2 for e in cl) / max(1, len(cl))
        print(f"  {OUT[o]:9s} n={len(atts)} warm={len(w)} cold={len(cl)} cheb={s:.3f}s ({s/solve:.1%}) per attempt {s/len(atts)*1e6:.0f}us cold-share={withcold:.1%} rows={(st.mean(e['m'] for e in evs) if evs else 0):.0f} condE p50={q(conds,.5):.1f} p99={q(conds,.99):.1f} cold undecided={und:.1%}")
    # D. facet-pair band
    print('\nfacet-pair bound classes (attempts with a facet): n, outcomes, Cheb s share of solve')
    def band(fp):
        if fp != fp or fp == float('inf'):
            return 'no bound'
        if fp <= 0.85e-8: return '<=0.85e-8 (certificate fires)'
        if fp <= 1e-8: return '(0.85e-8,1e-8]'
        if fp <= 1e-6: return '(1e-8,1e-6]'
        return '>1e-6'
    bd = collections.defaultdict(list)
    for a, c in ca.items():
        bd[band(float(c['fp_bound']))].append(a)
    for b, atts in sorted(bd.items()):
        evs = [e for a in atts for e in byatt.get(a, [])]
        s = sum(e['ns'] for e in evs) / 1e9
        oc = collections.Counter(OUT[int(ca[a]['outcome'])] for a in atts)
        print(f"  {b:32s} n={len(atts)} {dict(oc)} cheb={s:.3f}s ({s/solve:.1%}) lps={len(evs)}")
    # E. repeats
    seen = {}
    rep_same = rep_cross = 0
    rep_ns_same = rep_ns_cross = 0
    for e in ev:
        h = e['hash']
        if h in seen:
            if seen[h] == e['attempt'] and e['attempt'] > 0:
                rep_same += 1; rep_ns_same += e['ns']
            else:
                rep_cross += 1; rep_ns_cross += e['ns']
        else:
            seen[h] = e['attempt']
    print(f"\nrepeats of the same system (rows and rhs bit-identical): same attempt (warm then cold) {rep_same} LPs {rep_ns_same/1e9:.3f}s ({rep_ns_same/1e9/solve:.1%}); different attempt or site {rep_cross} LPs {rep_ns_cross/1e9:.3f}s ({rep_ns_cross/1e9/solve:.1%}); of {len(ev)} LPs, {len(set(e['hash'] for e in ev))} distinct systems")
    # per site repeats
    rs = collections.Counter(); rn = collections.Counter()
    seen2 = set()
    for e in ev:
        if e['hash'] in seen2:
            rs[(e['site'], e['warm'])] += 1; rn[(e['site'], e['warm'])] += e['ns']
        seen2.add(e['hash'])
    print('  repeat LPs by site:', {f"{SITE[k[0]]} {'warm' if k[1] else 'cold'}": (v, round(rn[k] / 1e9, 3)) for k, v in rs.items()})
    # F. warm -> cold
    agree = rescued = nowarm_cold = warmok_cold_wasted_ns = 0
    cold_total = 0; cold_ns_wasted = 0; cold_ns_rescue = 0; cold_ns_nowarm = 0
    rel = collections.Counter()
    for a, evs in byatt.items():
        w = [e for e in evs if e['warm'] and e['site'] == 1]
        c = [e for e in evs if (not e['warm']) and e['site'] == 2]
        if not c:
            continue
        cold_total += 1
        ce = c[0]
        wr = w[0]['radius'] if w else float('nan')
        cr = ce['radius']
        cdec = cr == cr and cr > THIN
        if wr != wr:
            rel['warm gave no result'] += 1; cold_ns_nowarm += ce['ns']
        elif cdec:
            rel['cold found radius > thin (warm <= thin: rescued)'] += 1; cold_ns_rescue += ce['ns']
        else:
            rel['cold agreed (both <= thin or empty)'] += 1; cold_ns_wasted += ce['ns']
    print(f"\ncold LPs after a warm LP, per attempt (thin = {THIN}): {cold_total} attempts ran a cold LP: {dict(rel)}")
    print(f"  cold time: agreed {cold_ns_wasted/1e9:.3f}s ({cold_ns_wasted/1e9/solve:.1%}), rescued {cold_ns_rescue/1e9:.3f}s, after no warm result {cold_ns_nowarm/1e9:.3f}s")
    # warm radius profile for refused attempts
    wr_ref = [byatt[a][0] for a in byatt if int(ca[a]['outcome']) != 0 and byatt[a] and byatt[a][0]['warm']]
    # G. neighbour sites radius profile
    nb = [e for e in ev if e['site'] in (3, 4)]
    emp = sum(1 for e in nb if e['radius'] != e['radius'] or e['radius'] <= 1e-9)
    print(f"\nneighbour/rank-1 Chebyshev LPs: {len(nb)}, no ball or radius <= 1e-9: {emp} ({emp/len(nb):.1%}); time of those {sum(e['ns'] for e in nb if e['radius'] != e['radius'] or e['radius']<=1e-9)/1e9:.3f}s")
    # per region counts
    nb_built = len(cls.get(0, []))
    print(f"per built region: attempts {len(cd)/nb_built:.2f}, warm LPs {sum(1 for e in ev if e['warm'])/nb_built:.2f}, cold (build) {sum(1 for e in ev if e['site']==2)/nb_built:.2f}, neighbour+rank-1 {len(nb)/nb_built:.2f}; winner regions ~{len([e for e in wv if e['warm']])}: winner LPs/region warm {len([e for e in wv if e['warm']])/nb_built:.2f} cold {len([e for e in wv if not e['warm']])/nb_built:.3f}")

print('\n\n===== extra: tails, retries, cold radius classes =====')
for prob in ['masses4_N3', 'masses4_N4', 'masses5_N3']:
    ev = load(D + prob + '__mplcp.events.tsv'); cd = load(D + prob + '__mplcp.cands.tsv'); wv = load(D + prob + '__comb.events.tsv')
    solve = SOLVE[prob]
    for e in ev + wv:
        e['ns'] = int(e['ns']); e['piv'] = int(e['piv']); e['warm'] = int(e['warm']); e['site'] = int(e['site']); e['attempt'] = int(e.get('attempt', 0)); e['radius'] = float(e['radius'])
    print(f'\n## {prob}')
    for name, evs in [('mplcp build-site LPs (warm+cold)', [e for e in ev if e['site'] in (1, 2)]), ('mplcp rank-1/neighbour/walk cold LPs', [e for e in ev if e['site'] in (3, 4, 8)]), ('winner LPs', wv)]:
        tot = sum(e['ns'] for e in evs)
        big = [e for e in evs if e['ns'] >= 1_000_000]
        print(f"  {name}: n={len(evs)} total {tot/1e9:.3f}s; LPs >= 1 ms: {len(big)} ({len(big)/len(evs):.2%} of calls) = {sum(e['ns'] for e in big)/tot:.1%} of the time, mean pivots {st.mean(e['piv'] for e in big) if big else 0:.0f} vs {st.mean(e['piv'] for e in evs if e['ns']<1_000_000):.0f} for the others; ns per pivot (all) {tot/max(1,sum(e['piv'] for e in evs)):.0f}")
    # retries
    byh = collections.defaultdict(list)
    for c in cd:
        byh[c['aset_hash']].append(c)
    byatt = collections.defaultdict(list)
    for e in ev:
        if e['attempt'] > 0:
            byatt[e['attempt']].append(e)
    first_t = retry_t = 0; first_n = retry_n = 0; retry_built = 0; retry_ref = 0; tl_ref = 0
    for h, cs in byh.items():
        cs.sort(key=lambda c: int(c['attempt']))
        for i, c in enumerate(cs):
            t = sum(e['ns'] for e in byatt.get(int(c['attempt']), []))
            if i == 0:
                first_t += t; first_n += 1
            else:
                retry_t += t; retry_n += 1
                if int(c['outcome']) == 0: retry_built += 1
                else: retry_ref += 1
    print(f"  attempts: first attempt of an active set {first_n} ({first_t/1e9:.3f}s Cheb), later attempts (retries) {retry_n} ({retry_t/1e9:.3f}s = {retry_t/1e9/solve:.1%} of solve): {retry_built} built, {retry_ref} refused again")
    # first attempt with tableau law that is refused and then retried
    # cold radius classes of refused attempts that ran a cold LP
    cl = collections.Counter()
    for c in cd:
        if int(c['outcome']) in (1, 2, 3):
            r = float(c['cold_radius'])
            if r != r: k = 'no cold radius (undecided / infeasible proof)'
            elif r < 1e-12: k = 'r < 1e-12'
            elif r < 1e-9: k = '1e-12 <= r < 1e-9'
            elif r <= 1e-8: k = '1e-9 <= r <= 1e-8'
            else: k = 'r > 1e-8'
            cl[k] += 1
    print('  cold radius of refused attempts:', dict(cl))
    # band: refused vs built Cheb time
    for lab, lo, hi in [('(1e-8,1e-6]', 1e-8, 1e-6)]:
        bt = rt = 0; bn = rn = 0
        for c in cd:
            fp = float(c['fp_bound'])
            if lo < fp <= hi:
                t = sum(e['ns'] for e in byatt.get(int(c['attempt']), []))
                if int(c['outcome']) == 0: bt += t; bn += 1
                else: rt += t; rn += 1
        print(f"  facet-pair band {lab}: built {bn} attempts {bt/1e9:.3f}s ({bt/1e9/solve:.1%}); refused {rn} attempts {rt/1e9:.3f}s ({rt/1e9/solve:.1%})")
    # time by outcome and warm/cold
    for o in (0, 1, 2, 3):
        evs = [e for c in cd if int(c['outcome']) == o for e in byatt.get(int(c['attempt']), [])]
        w = sum(e['ns'] for e in evs if e['warm']); cc = sum(e['ns'] for e in evs if not e['warm'])
        print(f"  {OUT[o]:9s}: warm {w/1e9:.3f}s ({w/1e9/solve:.1%}), cold {cc/1e9:.3f}s ({cc/1e9/solve:.1%})")
    # winner per-region
    print(f"  winner: LPs {len(wv)}, total {sum(e['ns'] for e in wv)/1e9:.3f}s; mplcp build-site LPs {len([e for e in ev if e['site'] in (1,2)])}, {sum(e['ns'] for e in ev if e['site'] in (1,2))/1e9:.3f}s")
