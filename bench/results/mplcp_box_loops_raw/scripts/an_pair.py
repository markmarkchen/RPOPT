import glob, re, sys, os, statistics as st, collections
# usage: an_pair.py <dir with <dump>.<alt>.<pos>_<tag>.txt> <ref tag> tag1 tag2 ...
d, ref, tags = sys.argv[1], sys.argv[2], sys.argv[3:]
pat = re.compile(r'first mean (\d+).*?rep mean (\d+)')
res = collections.defaultdict(lambda: collections.defaultdict(list))  # dump -> tag -> list of (first, rep) per alt
bad = collections.Counter()
for f in sorted(glob.glob(os.path.join(d, '*.txt'))):
    b = os.path.basename(f)
    m = re.match(r'(.+)\.(\d+)\.(\d+)_(\w+)\.txt$', b)
    if not m:
        continue
    dump, alt, pos, tag = m.group(1), int(m.group(2)), int(m.group(3)), m.group(4)
    t = open(f).read()
    mm = pat.search(t)
    mis = re.search(r'mismatches (\d+)', t)
    if mis and int(mis.group(1)) > 0:
        bad[(dump, tag)] = max(bad[(dump, tag)], int(mis.group(1)))
    if mm:
        res[dump][(tag, alt)].append((int(mm.group(1)), int(mm.group(2))))
print('| dump | ' + ' | '.join(f'{t}/{ref} first' for t in tags) + ' | ' + ' | '.join(f'{t}/{ref} rep' for t in tags) + ' | alts | ref first us |')
print('|' + '---|' * (2 * len(tags) + 3))
for dump in sorted(res):
    alts = sorted({a for (t, a) in res[dump] if t == ref})
    row1, row2 = [], []
    for t in tags:
        r1, r2 = [], []
        for a in alts:
            if (t, a) in res[dump] and (ref, a) in res[dump]:
                x, y = res[dump][(t, a)][0], res[dump][(ref, a)][0]
                if y[0] == 0 or y[1] == 0 or x[0] == 0 or x[1] == 0:
                    continue
                r1.append(x[0] / y[0])
                r2.append(x[1] / y[1])
        row1.append(f'{st.median(r1):.3f} ({min(r1):.2f}-{max(r1):.2f})' if r1 else '-')
        row2.append(f'{st.median(r2):.3f}' if r2 else '-')
    ref_first = st.median([res[dump][(ref, a)][0][0] for a in alts]) / 1000 if alts else 0
    print(f'| {dump} | ' + ' | '.join(row1) + ' | ' + ' | '.join(row2) + f' | {len(alts)} | {ref_first:.1f} |')
print('mismatch records (dump, tag):', dict(bad))
