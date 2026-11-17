import re, sys
def load(f):
    d = {}
    tot=0
    for l in open(f):
        m = re.match(r'\s*([\d,]+) \(\s*[\d.]+%\)\s+(\S.*)$', l)
        if m and ':' in m.group(2):
            k = re.sub(r'\s*\[[^\]]*\]$', '', m.group(2).strip())
            k = re.sub(r'^\S*?:(?=rpopt|<)', '', k)
            d[k] = d.get(k, 0) + int(m.group(1).replace(',', ''))
    return d
name = sys.argv[1]
a = load('cg/main.%s.ann' % name); b = load('cg/on.%s.ann' % name)
keys = set(a) | set(b)
rows = sorted(((b.get(k, 0) - a.get(k, 0), k) for k in keys), key=lambda x: -abs(x[0]))
print(name,'total main %d on %d change %+d (%.2f%%)' % (sum(a.values()), sum(b.values()), sum(b.values())-sum(a.values()), 100*(sum(b.values())/sum(a.values())-1)))
for d, k in rows[:int(sys.argv[2]) if len(sys.argv) > 2 else 12]:
    print('%+13d  main %12d on %12d  %s' % (d, a.get(k, 0), b.get(k, 0), k[-110:]))
