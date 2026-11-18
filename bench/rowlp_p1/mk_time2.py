#!/usr/bin/env python3
"""mk_time2.py <first-run manifest> <alts> <label>...: timing manifest (stdout) of the slow-problem experiment. Problems: the 9 significantly slower at setting 3 and 5 fast ones.
Labels main, main#2 and the given ones: `<bits>` = the branch with MPLCP_ROWLP=<bits>, `<bits>m<K>` = the same with MPLCP_ROWLP_MIN=<K>. Reps per problem and the split into
short (one task per alternation) and long (one task per pair) problems are taken from the first-run manifest."""
import sys
man, alts, labels = sys.argv[1], int(sys.argv[2]), sys.argv[3:]
want = "pop_085 pop_098 pop_004 pop_046 pop_069 pop_080 pop_053 pop_030 pop_010 masses4_N4 masses4_N3 pop_005 pop_097 pop_061".split()
info = {}
for l in open(man):
    p, reps, alt, labs = l.split()
    n = p.split("/")[-1][:-5]
    if n in want and alt == "0":
        info.setdefault(n, (p, reps, set()))[2].add(labs)
for n in want:
    p, reps, labs = info[n]
    long = any(x.startswith("main,") and x.count(",") == 1 and x != "main,main#2" for x in labs)
    for a in range(alts):
        if long:
            for lab in labels:
                print(p, 2, a, "main," + lab)
            print(p, 2, a, "main,main#2")
        else:
            print(p, reps, a, ",".join(["main", "main#2"] + labels))
