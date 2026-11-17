import os, re, sys, collections
G = '/tmp/mb_gate'
res = {}
for kind in ('hash', 'ws'):
    d = os.path.join(G, 'def', kind)
    names = sorted(f[:-4] for f in os.listdir(d) if f.endswith('.out'))
    tot = same_sets = same_out = 0
    bad = []
    missing = []
    off = []
    for n in names:
        a = os.path.join(d, n); b = os.path.join(G, 'inf', kind, n)
        if not os.path.exists(b + '.out'):
            missing.append(n); continue
        tot += 1
        sa = open(a + '.sets', 'rb').read() if os.path.exists(a + '.sets') else None
        sb = open(b + '.sets', 'rb').read() if os.path.exists(b + '.sets') else None
        if sa is not None and sa == sb: same_sets += 1
        else: bad.append(n)
        # region_hash line: hash field (floats included)
        oa = open(a + '.out').read(); ob = open(b + '.out').read()
        ha = re.findall(r' hash ([0-9a-f]{16})', oa); hb = re.findall(r' hash ([0-9a-f]{16})', ob)
        ca = re.findall(r' regions (\d+)', oa); cb = re.findall(r' regions (\d+)', ob)
        if kind == 'hash':
            if ha == hb and ha: same_out += 1
            m = re.search(r'box_chain regions (\d+) fallbacks (\d+) engine (\d+) switched_off (\w+)', oa)
            if m and m.group(4) == 'true': off.append(n)
        else:
            if oa.split('RESULT')[-1] == ob.split('RESULT')[-1]: same_out += 1
    print(kind, 'compared', tot, 'sets identical', same_sets, 'out/hash identical', same_out, 'missing inf', missing, 'sets differ', bad)
    print('  guard switched off in default run:', off)
