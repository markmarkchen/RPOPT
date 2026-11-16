import sys,glob,os,re,collections
d=sys.argv[1]  # dir with *.res and *.diff
base=sys.argv[2] if len(sys.argv)>2 else None
rows=collections.defaultdict(dict)
for f in sorted(glob.glob(d+'/*.res')):
    n=os.path.basename(f)[:-4]; p,v=n.split('__',1)
    t=open(f).read()
    m=re.search(r'RESULT (\S+) (\S+) base (\d+) sets (\d+) lost (\d+) gained (\d+) lost_qp_genuine (\d+) gained_qp_genuine (\d+)',t)
    if not m: rows[p][v]='??'; continue
    l,g=int(m[5]),int(m[6])
    rows[p][v]='=' if l==0 and g==0 else f'-{l}/+{g}'
    pr=re.search(r'prov_known (\d+) prov_probe (\d+) prov_new (\d+)',t)
    if pr: rows[p][v]+= f' [pk{pr[1]} pp{pr[2]} pn{pr[3]}]' if pr[1]!='0' or pr[2]!='0' else ''
vs=sorted({v for r in rows.values() for v in r})
print('| problem | '+' | '.join(vs)+' |'); print('|'+'---|'*(len(vs)+1))
for p in rows: print(f'| {p} | '+' | '.join(rows[p].get(v,'') for v in vs)+' |')
