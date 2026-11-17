import re, os
SOLVE = {'masses4_N3__mplcp': 1.83, 'masses4_N3__comb': 2.13, 'masses4_N4__mplcp': 16.38, 'masses4_N4__comb': 15.90, 'masses5_N3__mplcp': 7.13, 'masses5_N3__comb': 6.62,
         'pop_021__mplcp': 0.17, 'pop_021__graph': 0.16, 'rand_t10__mplcp': 4.24, 'rand_t10__graph': 3.75}
R = '/tmp/bbraw/rep/'
for tag, solve in SOLVE.items():
    cnt = {}
    for l in open('/tmp/bbraw/dump/%s.counts.tsv' % tag).read().strip().split('\n')[1:]:
        k, seen, kept, b = l.split('\t')
        cnt[k] = int(seen)
    print(f'\n{tag}: solve {solve} s')
    print('| kernel | calls | mean us (first call) | total s | share of solve |')
    print('|--|--:|--:|--:|--:|')
    for k in ['lp_rev', 'lp_dense', 'lp_small', 'cheb_cold', 'cheb_warm', 'flags', 'box', 'daqp']:
        f = R + '%s.%s.time.txt' % (tag, k)
        if not os.path.exists(f) or cnt.get(k, 0) == 0:
            continue
        s = open(f).read().strip().split('\n')[-1]
        mean = float(re.search(r'first mean ([\d.]+)', s).group(1))
        tot = cnt[k] * mean / 1e9
        print(f'| {k} | {cnt[k]} | {mean/1e3:.1f} | {tot:.2f} | {tot/solve:.1%} |')
