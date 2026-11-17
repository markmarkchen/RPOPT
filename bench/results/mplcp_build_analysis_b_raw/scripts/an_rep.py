import glob, os, re, collections
R = '/tmp/bbraw/rep/'
rows = {}
for f in sorted(glob.glob(R + '*.time.txt')):
    k = os.path.basename(f)[:-9]
    lines = open(f).read().strip().split('\n')
    node = lines[0]
    d = lines[-1].split('\t')
    kv = {}
    for x in d[1:]:
        m = re.match(r'(.*?)[ ]((?:[-\d.e+]+ ?)+|.*)$', x)
        kv[x.split(' ')[0] if not '/' in x else x.rsplit(' ', 1)[0]] = x
    s = lines[-1]
    g = lambda pat: re.search(pat, s)
    rec = dict(
        node=node.split()[1], load=node.split()[3],
        n=int(g(r'records (\d+)').group(1)), bad=int(g(r'mismatches (\d+)').group(1)),
        fmean=float(g(r'first mean ([\d.]+)').group(1)), f50=int(g(r'first mean [\d.]+ p10 \d+ p50 (\d+)').group(1)),
        f90=int(g(r'first mean [\d.]+ p10 \d+ p50 \d+ p90 (\d+)').group(1)),
        rmean=float(g(r'rep mean ([\d.]+)').group(1)), r50=int(g(r'rep mean [\d.]+ p10 \d+ p50 (\d+)').group(1)),
        rows=int(g(r'median rows (\d+)').group(1)), cols=int(g(r'cols (\d+)').group(1)))
    for nm in ['cycles', 'instructions', 'branches', 'branch_misses', 'l1d_read_misses']:
        m = g(nm + r'/call ([\d.]+)')
        rec[nm] = float(m.group(1)) if m else None
    m = g(r'max_multiplex_scale ([\d.inf]+)')
    rec['scale'] = m.group(1) if m else None
    rows[k] = rec
cg = {}
for f in glob.glob(R + '*.cg.txt'):
    k = os.path.basename(f)[:-7]
    a = int(re.search(r'Collected : (\d+)', open(f).read()).group(1))
    p = int(re.search(r'Collected : (\d+)', open(R + k + '.cgp.txt').read()).group(1))
    bad = re.search(r'mismatches (\d+)', open(f).read()).group(1)
    n = int(re.search(r'records (\d+)', open(f).read()).group(1))
    cg[k] = ((a - p) / n, n, bad)
print('| run.kernel | recs | mism | rows x cols | first p50 us | first mean us | first p90 us | rep p50 us | rep mean us | instr/call (perf) | callgrind Ir/call | cycles/call | IPC | br-miss/call | L1D miss/call | mpx |')
print('|--|--|--|--|--|--|--|--|--|--|--|--|--|--|--|--|')
for k, r in rows.items():
    c = cg.get(k)
    ipc = r['instructions'] / r['cycles'] if r['cycles'] else 0
    print(f"| {k} | {r['n']} | {r['bad']} | {r['rows']}x{r['cols']} | {r['f50']/1e3:.1f} | {r['fmean']/1e3:.1f} | {r['f90']/1e3:.1f} | {r['r50']/1e3:.1f} | {r['rmean']/1e3:.1f} | {r['instructions']:.0f} | {('%.0f' % c[0]) if c else '-'} | {r['cycles']:.0f} | {ipc:.2f} | {r['branch_misses']:.0f} | {r['l1d_read_misses']:.0f} | {r['scale']} |")

print('\n\nFINAL TABLE')
cnt = {}
for f in glob.glob('/tmp/bbraw/dump/*.counts.tsv'):
    t = os.path.basename(f).replace('.counts.tsv', '')
    for l in open(f).read().strip().split('\n')[1:]:
        k, seen, kept, b = l.split('\t')
        cnt[t + '.' + k] = int(seen)
order = ['pop_021__mplcp', 'pop_021__graph', 'rand_t10__mplcp', 'rand_t10__graph', 'masses4_N4__mplcp', 'masses4_N4__comb']
print('| run | kernel | calls | rows x cols | first p50 / mean / p90 (us) | repeat mean (us) | callgrind Ir/call (300 recs) | ns per Ir | perf cycles/call |')
print('|--|--|--:|--|--|--:|--:|--:|--:|')
for t in order:
    for k in ['box', 'lp_rev', 'lp_dense', 'cheb_cold', 'cheb_warm', 'flags', 'daqp']:
        key = f'{t}.{k}'
        r = rows.get(key)
        if not r or r['n'] < 100:
            continue
        c = cg.get(key)
        nsir = f"{r['fmean']/c[0]:.3f}" if c else '-'
        print(f"| {t} | {k} | {cnt[key]} | {r['rows']}x{r['cols']} | {r['f50']/1e3:.1f} / {r['fmean']/1e3:.1f} / {r['f90']/1e3:.1f} | {r['rmean']/1e3:.1f} | {('%.0f' % c[0]) if c else '-'} | {nsir} | {r['cycles']:.0f} |")
