#!/usr/bin/env python3
"""diag2 gap ledger: reads out/pair_*, plong_*, led_*, cen_* and writes tables (markdown) to stdout sections and a json of numbers.
usage: analyze_ledger.py <outdir> <list.txt> <goal_status_4 numbers json> <old counters tsv>"""
import glob, json, os, statistics as st, sys, csv
import math

OUT, LIST = sys.argv[1], sys.argv[2]
OLD = sys.argv[3] if len(sys.argv) > 3 else None
probs = []  # name winner nt role regions mplcp_gs winner_gs
for l in open(LIST):
    c = l.split()
    probs.append(dict(name=c[0], winner=c[1], nt=int(c[2]), regions_gs=int(c[3]), mplcp_gs=float(c[4]), winner_gs=float(c[5]), role=c[6]))
LONG = {'pop_097', 'masses4_N4', 'rand_t8_x6_m24_s0', 'masses5_N3', 'rand_t10_x6_m24_s0'}


def fam(n):
    return 'masses' if n.startswith('masses') else 'pop' if n.startswith('pop') else 'rand'


def med(v):
    return st.median(v) if v else float('nan')


# ---------------- phase 0
P0 = {}
for p in probs:
    n, w = p['name'], p['winner']
    r = dict(ratios=[], aa=[], m=[], w=[], reg_m=None, reg_w=None, nodes=[], loads=[])
    if n in LONG:
        for f in sorted(glob.glob(f'{OUT}/plong_{n}_*_*.json')):
            d = json.load(open(f))
            x = d['res']
            ma, mb = st.mean(x['A_ms']), st.mean(x['B_ms'])
            if d['pair'] == 0:
                r['ratios'].append(ma / mb); r['m'].append(ma); r['w'].append(mb)
                r['reg_m'], r['reg_w'] = x['A_regions'], x['B_regions']
                r['nodes'].append(d['node']); r['loads'].append(x['load_start'])
            else:
                r['aa'].append(ma / mb)
    else:
        for f in sorted(glob.glob(f'{OUT}/pair_{n}_*.json')):
            d = json.load(open(f))['res']
            r['ratios'].append(d['mplcp']['ms'] / d[w]['ms']); r['aa'].append(d['mplcp_aa']['ms'] / d['mplcp']['ms'])
            r['m'].append(d['mplcp']['ms']); r['w'].append(d[w]['ms'])
            r['reg_m'], r['reg_w'] = d['mplcp']['regions'], d[w]['regions']
            r['nodes'].append(json.load(open(f))['node']); r['loads'].append(d['load_start'])
    P0[n] = r


def sp(p):
    r = P0[p['name']]
    return dict(ratio=med(r['ratios']), lo=min(r['ratios'], default=float('nan')), hi=max(r['ratios'], default=float('nan')), aa=med(r['aa']),
                m=med(r['m']), w=med(r['w']), n=len(r['ratios']))


# ---------------- phase 1
def led(n, a):
    f = f'{OUT}/led_{n}_{a}.json'
    return json.load(open(f)) if os.path.exists(f) and os.path.getsize(f) else None


def cen(n, a):
    f = f'{OUT}/cen_{n}_{a}.json'
    if not (os.path.exists(f) and os.path.getsize(f)):
        return None
    try:
        return json.load(open(f))
    except Exception:
        return None


def build_ns(d):
    """sum of the build phase timers of a winner (BOX_FB is a subset of BOX)."""
    s = 0
    for o in ('o0', 'o1', 'o2'):
        ns = d[o]['ns']
        s += sum(v for i, v in enumerate(ns) if i != 6)
    return s


def build_lps(d):
    return sum(sum(d[o]['lp']) for o in ('o0', 'o1', 'o2'))


def box_chain_obj(d):
    return sum(d[o]['ct'][3] - d[o]['ct'][4] for o in ('o0', 'o1', 'o2'))


LEDG = {}
for p in probs:
    n, w = p['name'], p['winner']
    t = sp(p)
    dm, dw = led(n, 'mplcp'), led(n, w)
    cm, cw = cen(n, 'mplcp'), cen(n, w)
    if not (dm and dw) or t['n'] == 0:
        continue
    L = {}
    Tm, Tw = t['m'], t['w']
    Rm, Rw = t['reg_m'] if False else P0[n]['reg_m'], P0[n]['reg_w']
    # mplcp timer solve
    tm = dm['solve_ms']
    bm = sum(sum(x) for x in dm['b_ns']) / 1e6
    sm = sum(dm['sc_ns']) / 1e6
    L['m_build_sh'], L['m_search_sh'] = bm / tm, sm / tm
    L['m_other_sh'] = 1 - L['m_build_sh'] - L['m_search_sh']
    tw = dw['solve_ms']
    bw = build_ns(dw) / 1e6
    L['w_build_sh'] = bw / tw
    Bm, Sm = L['m_build_sh'] * Tm, L['m_search_sh'] * Tm
    Bw, NBw = L['w_build_sh'] * Tw, (1 - L['w_build_sh']) * Tw
    NBm = Tm - Bm
    # events
    lpm_total = dm['lp_calls']
    lpm_b = build_lps(dm)
    Em_b = lpm_b + box_chain_obj(dm)
    qp_m = sum(cm['calls'][1]) if cm else 0
    qp_w = sum(cw['calls'][1]) if cw else 0
    Em_nb = (lpm_total - lpm_b) + qp_m
    lpw_total = dw['lp_calls']
    lpw_b = build_lps(dw)
    Ew_b = lpw_b
    Ew_nb = (lpw_total - lpw_b) + qp_w
    L.update(Rm=Rm, Rw=Rw, Em_b=Em_b, Ew_b=Ew_b, Em_nb=Em_nb, Ew_nb=Ew_nb, Bm=Bm, Sm=Sm, NBm=NBm, Bw=Bw, NBw=NBw, Tm=Tm, Tw=Tw)
    gap = Tm - Tw
    ex = (Rm - Rw) / Rw * Tw
    parts = {'extra': ex}
    for nm, Xm, Em, Xw, Ew in (('build', Bm, Em_b, Bw, Ew_b), ('nonbuild', NBm, Em_nb, NBw, Ew_nb)):
        em, ew = Em / Rm, Ew / Rw
        cm_, cw_ = (Xm / Em if Em else 0.0), (Xw / Ew if Ew else 0.0)
        if nm == 'nonbuild' and ew < 0.2:
            parts[nm + '_count'] = 0.0
            parts[nm + '_unit'] = Xm - (Rm / Rw) * Xw
        else:
            parts[nm + '_count'] = Rm * (em - ew) * cw_
            parts[nm + '_unit'] = Rm * em * (cm_ - cw_)
    L['gap'] = gap
    L['parts'] = parts
    L['check'] = gap - sum(parts.values())
    L['dm'], L['dw'], L['cm'], L['cw'] = dm, dw, cm, cw
    LEDG[n] = L


def f(x, d=1):
    return 'nan' if x is None or (isinstance(x, float) and math.isnan(x)) else f'{x:.{d}f}'


def pct(x, d=1):
    return f(100 * x, d)


out = []
w_ = out.append
# ---- table 1
w_('### T1. Paired timing against the winner (phase 0)\n')
w_('| family | params | problem | role | regions mplcp / winner | winner | mplcp ms | winner ms | ratio (median) | range | A/A | goal status 4 | n tasks | nodes | load at start (median) |')
w_('|---|---:|---|---|---|---|---:|---:|---:|---|---:|---:|---:|---:|---:|')
for p in probs:
    r, t = P0[p['name']], sp(p)
    nodes = len(set(r['nodes']))
    w_(f"| {fam(p['name'])} | {p['nt']} | {p['name']} | {p['role']} | {r['reg_m']} / {r['reg_w']} | {p['winner']} | {f(t['m'],2)} | {f(t['w'],2)} | {f(t['ratio'],3)} | {f(t['lo'],2)} to {f(t['hi'],2)} | {f(t['aa'],3)} | {f(p['mplcp_gs']/p['winner_gs'],3)} | {t['n']} | {nodes} | {f(med(r['loads']),0)} |")
aa_all = [sp(p)['aa'] for p in probs if P0[p['name']]['aa']]
w_(f"\nA/A median over the problems {f(med(aa_all),3)}, range {f(min(aa_all),3)} to {f(max(aa_all),3)}.\n")
json.dump({p['name']: sp(p) for p in probs}, open(f'{OUT}/../p0_summary.json', 'w'))

# ---- table 2
w_('### T2. Gap split (percent of mplcp time; the five parts add to the gap)\n')
w_('| problem | ratio | gap ms | gap % | extra regions | build: events per region | build: cost per event | search+other: event count | search+other: non-LP and unit cost | read as |')
w_('|---|---:|---:|---:|---:|---:|---:|---:|---:|---|')
for p in probs:
    n = p['name']
    if n not in LEDG:
        continue
    L, t = LEDG[n], sp(p)
    pa = L['parts']
    tag = 'noise (0.93 to 1.07)' if 0.93 <= t['ratio'] <= 1.07 else ('mplcp faster' if t['ratio'] < 0.93 else '')
    q = lambda k: pct(pa[k] / L['Tm'])
    w_(f"| {n} | {f(t['ratio'],3)} | {f(L['gap'],2)} | {pct(L['gap']/L['Tm'])} | {q('extra')} | {q('build_count')} | {q('build_unit')} | {q('nonbuild_count')} | {q('nonbuild_unit')} | {tag} |")
w_('')
# ---- table 3 us per region
w_('### T3. Time per output region, side by side (us)\n')
w_('| problem | mplcp build | mplcp search | mplcp other | mplcp total | winner build | winner non-build | winner total | build events per region (m / w) | us per build event (m / w) | non-build events per region (m / w) |')
w_('|---|---:|---:|---:|---:|---:|---:|---:|---|---|---|')
T3 = {}
for p in probs:
    n = p['name']
    if n not in LEDG:
        continue
    L = LEDG[n]
    Rm, Rw = L['Rm'], L['Rw']
    mb, ms_, mo = L['Bm'] * 1e3 / Rm, L['Sm'] * 1e3 / Rm, (L['Tm'] - L['Bm'] - L['Sm']) * 1e3 / Rm
    wb, wn = L['Bw'] * 1e3 / Rw, L['NBw'] * 1e3 / Rw
    T3[n] = dict(mb=mb, ms=ms_, mo=mo, wb=wb, wn=wn)
    w_(f"| {n} | {f(mb)} | {f(ms_)} | {f(mo)} | {f(mb+ms_+mo)} | {f(wb)} | {f(wn)} | {f(wb+wn)} | {f(L['Em_b']/Rm)} / {f(L['Ew_b']/Rw)} | {f(L['Bm']*1e3/max(L['Em_b'],1),2)} / {f(L['Bw']*1e3/max(L['Ew_b'],1),2)} | {f(L['Em_nb']/Rm,2)} / {f(L['Ew_nb']/Rw,2)} |")
w_('')
# ---- table 4 phases (shares of mplcp timer solve)
BPH = ["law_tab", "law_kkt", "start_lp", "cheb", "clip", "box", "box_fb", "rows", "shared", "facet", "guard", "misc"]
SC = ["with_cand", "th_omega_single", "th_omega_multi", "th_lambda_single", "th_lambda_multi", "th_regular_single", "th_regular_multi", "c1_known_noctx", "c1_known_not_single",
      "c1_known_single_lookup_fail", "c1_known_single_slot_not_built", "r1_pm_empty", "r1_all_known", "r1_members_empty", "cert_skip", "walk_empty", "other_empty"]
w_('### T4. Where mplcp spends the solve (percent of the timer solve)\n')
w_('| problem | build: box chain | build: rows | build: cheb + start | build: law + facet + guard + shared | build: refused builds | search: with candidate | search: Case-1 known | search: rank-1 answered, no candidate (pm empty + all known + members empty) | search: other | per-region overhead | tableau resolve | walks |')
w_('|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|')
T4 = {}
for p in probs:
    n = p['name']
    if n not in LEDG:
        continue
    d = LEDG[n]['dm']
    tm = d['solve_ms'] * 1e6
    o0 = d['o0']['ns']
    ph = lambda i: sum(d[o]['ns'][i] for o in ('o0', 'o1', 'o2'))
    refused = sum(d['b_ns'][1][:]) if len(d['b_ns']) > 1 else 0
    # b_ns[0] built at first attempt, b_ns[1] other (refused / retried)
    sc = d['sc_ns']
    norec = sc[11] + sc[12] + sc[13]
    c1k = sum(sc[7:11])
    oth = sum(sc) - sc[0] - norec - c1k
    ov = sum(d['ov_ns'][:6]) - d['ov_ns'][2] - d['ov_ns'][3] * 0  # facet loop wall (2) is search itself; keep other slots
    walk = d['walk_ns'][0] if d.get('walk_ns') else 0
    row = dict(box=ph(5) / tm, rows=ph(7) / tm, cheb=(ph(3) + ph(2)) / tm, rest=(ph(0) + ph(1) + ph(9) + ph(10) + ph(8) + ph(4)) / tm, refused=(sum(d['b_ns'][1]) + sum(d['b_ns'][0][2:])) / tm,
               wc=sc[0] / tm, c1k=c1k / tm, norec=norec / tm, oth=oth / tm, ov=ov / tm, tab=d['tab_ns'] / tm, walk=walk / tm)
    T4[n] = row
    w_(f"| {n} | {pct(row['box'])} | {pct(row['rows'])} | {pct(row['cheb'])} | {pct(row['rest'])} | {pct(row['refused'])} | {pct(row['wc'])} | {pct(row['c1k'])} | {pct(row['norec'])} | {pct(row['oth'])} | {pct(row['ov'])} | {pct(row['tab'])} | {pct(row['walk'])} |")
w_('')
# ---- table 5 rank-1 phases (flat loop laps)
w_('### T5. Rank-1 searches that return nothing, by phase (percent of the timer solve; slots of the flat member loop laps)\n')
w_('| problem | class | facets | entry to member list | polytope setup | cuts | witness | two-row + DAQP | LP | members tested | empty by constant cut | emptied by two-row/DAQP | emptied by LP | emitted by witness | emitted by LP | members known |')
w_('|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|')
T5 = {}
for p in probs:
    n = p['name']
    if n not in LEDG:
        continue
    d = LEDG[n]['dm']
    tm = d['solve_ms'] * 1e6
    for cls, nm in ((12, 'all known'), (13, 'members empty'), (11, 'pm empty')):
        r = d['r1'][cls]
        cnt = d['sc_n'][cls]
        if cnt == 0:
            continue
        T5.setdefault(n, {})[nm] = r
        w_(f"| {n} | {nm} | {cnt} | {pct(r[0]/tm,2)} | {pct(r[1]/tm,2)} | {pct(r[2]/tm,2)} | {pct(r[3]/tm,2)} | {pct(r[4]/tm,2)} | {pct(r[5]/tm,2)} | {r[6]} | {r[7]} | {r[8]} | {r[9]} | {r[10]} | {r[11]} | {r[12]} |")
w_('')
open(f'{OUT}/../tables_1_5.md', 'w').write('\n'.join(out))
json.dump(dict(T3=T3, T4=T4), open(f'{OUT}/../tables_json.json', 'w'))
print('\n'.join(out))
