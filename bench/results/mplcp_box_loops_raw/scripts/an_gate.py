import glob, os, re, sys, collections
root = sys.argv[1]  # out/gate
def rh_line(p):
    t = open(p).read()
    m = re.findall(r'\S+ (?:mplcp|combinatorial_graph) regions \d+ facet_rows \d+ hash \w+ sets \w+', t)
    m2 = re.findall(r'regions \d+ facet_rows \d+ hash \w+ sets \w+', t)
    return m2[-1] if m2 else None
summary = collections.OrderedDict()
for alg in ['mplcp', 'combinatorial_graph']:
    same = diff = dnf_both = dnf_one = missing = 0
    diffs = []
    names = sorted(os.path.basename(p)[:-4] for p in glob.glob(f'{root}/main0/{alg}/*.out'))
    dn = sorted(os.path.basename(p)[:-4] for p in glob.glob(f'{root}/main0/{alg}/*.dnf'))
    allnames = sorted(set(names) | set(dn) | {os.path.basename(p)[:-4] for p in glob.glob(f'{root}/fin/{alg}/*.out')} | {os.path.basename(p)[:-4] for p in glob.glob(f'{root}/fin/{alg}/*.dnf')})
    for n in allnames:
        a, b = f'{root}/main0/{alg}/{n}', f'{root}/fin/{alg}/{n}'
        ao, bo = os.path.exists(a + '.out'), os.path.exists(b + '.out')
        if not ao and not bo:
            if os.path.exists(a + '.dnf') and os.path.exists(b + '.dnf'):
                dnf_both += 1
            else:
                missing += 1
            continue
        if ao != bo:
            dnf_one += 1
            diffs.append((n, 'one side DNF'))
            continue
        la, lb = rh_line(a + '.out'), rh_line(b + '.out')
        sa, sb = open(a + '.sets').read() if os.path.exists(a + '.sets') else None, open(b + '.sets').read() if os.path.exists(b + '.sets') else None
        if la == lb and sa == sb and la is not None:
            same += 1
        else:
            diff += 1
            diffs.append((n, la, lb, sa == sb))
    summary[alg] = (len(allnames), same, diff, dnf_both, dnf_one, missing, diffs)
for alg, (tot, same, diff, dnf_both, dnf_one, missing, diffs) in summary.items():
    print(f'{alg}: problems {tot}, identical (hash line and sorted sets) {same}, different {diff}, DNF on both {dnf_both}, DNF on one {dnf_one}, missing {missing}')
    for d in diffs[:10]:
        print('   ', d)
# walk_scale
same = diff = dnf_both = missing = 0
diffs = []
names = sorted({os.path.basename(p)[:-4] for p in glob.glob(f'{root}/main0/ws/*.res')} | {os.path.basename(p)[:-4] for p in glob.glob(f'{root}/main0/ws/*.dnf')})
for n in names:
    a, b = f'{root}/main0/ws/{n}', f'{root}/fin/ws/{n}'
    if os.path.exists(a + '.dnf') and os.path.exists(b + '.dnf'):
        dnf_both += 1
        continue
    if not (os.path.exists(a + '.res') and os.path.exists(b + '.res')):
        missing += 1
        continue
    ra, rb = open(a + '.res').read(), open(b + '.res').read()
    sa, sb = open(a + '.sets').read(), open(b + '.sets').read()
    # compare the RESULT line without timing fields
    strip = lambda s: re.sub(r'(time|solve_s|secs?)\S* [0-9.]+', '', s)
    if sa == sb and strip(ra) == strip(rb):
        same += 1
    else:
        diff += 1
        diffs.append((n, sa == sb))
print(f'walk_scale: variants {len(names)}, identical (RESULT line and sorted sets) {same}, different {diff}, DNF both {dnf_both}, missing {missing}')
for d in diffs[:10]:
    print('   ', d)
