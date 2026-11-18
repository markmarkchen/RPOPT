#!/usr/bin/env python3
"""tests_sum.py <tests/out dir>: pass, fail and ignored counts of the one-test tasks (files <k>.txt = normal run, i<k>.txt = --ignored run), per test binary, and the failures."""
import glob, os, re, collections, sys
d = sys.argv[1]
for tag, ign in (("normal", False), ("--ignored", True)):
    per = collections.defaultdict(collections.Counter)
    bad = []
    for f in sorted(glob.glob(d + "/*.txt")):
        isign = os.path.basename(f).startswith("i")
        if isign != ign:
            continue
        s = open(f).read().strip()
        m = re.match(r"(\S+?)-[0-9a-f]+ (\S+) rc=(\d+) :: test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored", s)
        if not m:
            bad.append(s)
            continue
        b, t, rc, res, p, fa, ig = m.groups()
        per[b]["passed"] += int(p); per[b]["failed"] += int(fa); per[b]["ignored"] += int(ig)
        if rc != "0":
            bad.append(s)
    tot = collections.Counter()
    for b, c in sorted(per.items()):
        print(f"{tag:10s} {b:22s} passed {c['passed']:3d} failed {c['failed']:3d} ignored {c['ignored']:3d}")
        tot.update(c)
    print(f"{tag:10s} TOTAL passed {tot['passed']} failed {tot['failed']} ignored {tot['ignored']}")
    for s in bad:
        print("  BAD:", s[:200])
