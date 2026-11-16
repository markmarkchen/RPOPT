import sys,glob,os,collections,re
for f in sorted(glob.glob(sys.argv[1]+'/*.diff')):
    c=collections.Counter()
    for l in open(f):
        w=l.split(); k=w[0]; v='qp_other' if 'qp_other' in l else w[-1]
        c[k+':'+v]+=1
    if c: print(os.path.basename(f)[:-5], dict(c))
