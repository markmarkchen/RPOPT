import re, sys
def load(f):
    d = {}
    for l in open(f):
        m = re.match(r'\s*([\d,]+) \(\s*[\d.]+%\)\s+(\S.*)$', l)
        if m and ':' in m.group(2):
            k = re.sub(r'\s*\[[^\]]*\]$', '', m.group(2).strip())
            k = re.sub(r'^\S*?:(?=rpopt|<)', '', k)
            d[k] = d.get(k, 0) + int(m.group(1).replace(',', ''))
    return d
name = sys.argv[1]
a = load('cg/main.%s.ann' % name)
b = load('cg/'+(sys.argv[3] if len(sys.argv)>3 else 'q1b')+'.%s.ann' % name)
keys = set(a) | set(b)
rows = sorted(((b.get(k, 0) - a.get(k, 0), k) for k in keys), key=lambda x: -abs(x[0]))
tot = sum(b.values()) - sum(a.values())
print('total change %+d' % tot)
for d, k in rows[:int(sys.argv[2]) if len(sys.argv) > 2 else 14]:
    print('%+13d  main %12d q1b %12d  %s' % (d, a.get(k, 0), b.get(k, 0), k[-100:]))
