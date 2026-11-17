import re, sys, collections, os
D = '/tmp/d2/out/'
pat = re.compile(r'^\s*([\d,]+)\s+\(\s*[\d.]+%\)\s+(.*?\.rs|\?\?\?):(.+?)(?: \[.*\])?$')

def parse(fn):
    tot = None
    rows = []
    for line in open(fn):
        if 'PROGRAM TOTALS' in line:
            tot = int(line.split()[0].replace(',', ''))
        m = pat.match(line.rstrip())
        if m:
            rows.append((int(m.group(1).replace(',', '')), m.group(3).strip()))
    return tot, rows

def selfsum(fn):
    tot, rows = parse(fn)
    d = collections.Counter()
    for v, f in rows:
        d[f] += v
    return tot, d

def inclmax(fn):
    tot, rows = parse(fn)
    d = {}
    for v, f in rows:
        d[f] = max(d.get(f, 0), v)
    return tot, d

ALLOC = ('malloc', 'free', 'calloc', 'realloc', '_int_', 'cfree', 'posix_memalign', 'malloc_consolidate', 'unlink_chunk', '__libc_', 'sysmalloc')

def group(f):
    if f.startswith('rpopt::boxlp'):
        return 'box chain (boxlp)'
    if f.startswith('rpopt::solver::lp_core') or f.startswith('rpopt::solver::lp_rev') or f.startswith('rpopt::solver::lp') or f.startswith('rpopt::lp'):
        return 'LP engine (solver::lp*)'
    if f.startswith('rpopt::algorithms::mplcp_build'):
        return 'mplcp_build (build_region)'
    if f.startswith('rpopt::algorithms::mplcp::') or f.startswith('rpopt::algorithms::mplcp_'):
        return 'mplcp.rs (search, neighbours, rank-1, law)'
    if 'pdaqp' in f or 'daqp' in f.lower():
        return 'DAQP / parametric_daqp'
    if f.startswith('rpopt::algorithms::combinatorial') or f.startswith('rpopt::algorithms::graph'):
        return 'winner search code (combinatorial*, graph)'
    if f.startswith('rpopt::mpqp_utils') or f.startswith('rpopt::utils'):
        return 'utils / mpqp_utils'
    if f.startswith('rpopt::linalg') or f.startswith('rpopt::linear'):
        return 'linalg'
    if f.startswith('rpopt::'):
        return 'other rpopt'
    if any(f.startswith(a) or f == a for a in ALLOC):
        return 'allocator (libc)'
    if f.startswith('__memcpy') or f.startswith('__memset') or f.startswith('memcpy') or f.startswith('memset') or 'memmove' in f:
        return 'memcpy/memset'
    return 'std/other/libc (' + ('hash' if 'hash' in f.lower() else 'misc') + ')'

def table(name, a, b, la, lb):
    ta, da = selfsum(D + name + '__' + a + '.self.txt')
    tb, db = selfsum(D + name + '__' + b + '.self.txt')
    ga = collections.Counter(); gb = collections.Counter()
    for f, v in da.items(): ga[group(f)] += v
    for f, v in db.items(): gb[group(f)] += v
    out = []
    out.append(f'| group (self Ir, M) | {la} | share | {lb} | share | {la} minus {lb} |')
    out.append('|:--|--:|--:|--:|--:|--:|')
    keys = sorted(set(ga) | set(gb), key=lambda k: -(ga[k] + gb[k]))
    for k in keys:
        out.append(f'| {k} | {ga[k]/1e6:,.1f} | {100*ga[k]/ta:.1f}% | {gb[k]/1e6:,.1f} | {100*gb[k]/tb:.1f}% | {(ga[k]-gb[k])/1e6:+,.1f} |')
    out.append(f'| **total** | {ta/1e6:,.1f} | | {tb/1e6:,.1f} | | {(ta-tb)/1e6:+,.1f} |')
    return '\n'.join(out), ta, tb

KEYS = ['rpopt::boxlp::box_chain_cut', 'rpopt::algorithms::mplcp::adjacent', 'rpopt::algorithms::mplcp::facet_polytope',
        'rpopt::algorithms::mplcp_build::build_region', 'rpopt::utils::chebyshev_ball', 'rpopt::solver::lp_core::rev::run',
        'rpopt::solver::lp_core::rev::iterate', 'rpopt::pdaqp::daqp::Daqp::run', 'rpopt::algorithms::mplcp::null_basis',
        'rpopt::algorithms::mplcp::rank1_members_flat', 'rpopt::mpqp_utils::propagate_box', 'rpopt::boxlp::init_state',
        'rpopt::algorithms::mplcp::solve', 'rpopt::algorithms::mplcp::mplcp', 'rpopt::program::MpProgram::from_json_file']

def top(name, alg, n=14):
    tot, d = selfsum(D + name + '__' + alg + '.self.txt')
    return [(f, v) for f, v in d.most_common(n)], tot

if __name__ == '__main__':
    pairs = [l.split() for l in open('/tmp/d2/pairs.txt') if l.strip()]
    for name, a, b in pairs:
        if not os.path.exists(D + name + '__' + b + '.self.txt'):
            continue
        t, ta, tb = table(name, a, b, a, b)
        print(f'### {name}: {a} against {b} (ratio {ta/tb:.2f})\n')
        print(t + '\n')
        for alg in (a, b):
            tot, d = inclmax(D + name + '__' + alg + '.incl.txt')
            hits = [(k.split('::', 2)[-1], d[k]) for k in KEYS if k in d]
            print(f'inclusive, {alg}: ' + '; '.join(f'{k} {v/1e6:,.0f} M ({100*v/tot:.1f}%)' for k, v in hits) + '\n')
