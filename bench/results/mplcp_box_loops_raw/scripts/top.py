import sys, re
fn, sect, minb, minir = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
txt = open(fn).read().split('-- Auto-annotated source:')
pat = re.compile(r'^\s*' + r'([\d,\.]+)\s+' * 13 + r'(.*)$')
for t in txt:
    if not t.strip().startswith(sect):
        continue
    for l in t.split('\n'):
        m = pat.match(l)
        if not m:
            continue
        v = [0 if x == '.' else int(x.replace(',', '')) for x in m.groups()[:13]]
        if v[10] >= minb or v[0] >= minir:
            print(f"Ir {v[0]:>10,} Bc {v[9]:>9,} Bcm {v[10]:>8,} D1mr {v[4]:>7,} | {m.group(14)[:110]}")
