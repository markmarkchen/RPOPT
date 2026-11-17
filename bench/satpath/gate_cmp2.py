#!/usr/bin/env python3
"""gate_cmp2.py <out/gate_dir> <baseline dir suffix, e.g. m0> <suffix> [<suffix> ...]: sorted sets of <kind>_<baseline> against <kind>_<suffix> per kind, with
the satpath counters of each mode summed (stage 2 counters included)."""
import glob, os, re, sys, collections
d, basem = sys.argv[1], sys.argv[2]
def stats(err):
    try:
        t = open(err).read()
    except OSError:
        return None
    m = re.search(r"satpath SatStats \{(.*?)\}\s*$", t, re.M)
    if not m:
        return None
    body = m.group(1)
    out = {}
    for k, v in re.findall(r"(\w+): (\d+)", body):
        out[k] = int(v)
    for k, v in re.findall(r"(\w+): \[([0-9, ]*)\]", body):
        out[k] = [int(x) for x in v.split(",")]
    return out
for suf in sys.argv[3:]:
    for kind in ("hash", "ws"):
        base = {os.path.basename(f)[:-4]: f for f in glob.glob(f"{d}/{kind}_{basem}/*.out")}
        same, bad, miss = 0, [], []
        tot = collections.Counter()
        arr = collections.defaultdict(lambda: [0] * 16)
        for n, f in sorted(base.items()):
            g = f"{d}/{kind}_{suf}/{n}.out"
            if not os.path.exists(g):
                miss.append(n)
                continue
            if open(f[:-4] + ".sets").read() == open(g[:-4] + ".sets").read():
                same += 1
            else:
                bad.append(n)
            s = stats(g[:-4] + ".err")
            if s:
                for k, v in s.items():
                    if isinstance(v, list):
                        arr[k] = [a + b for a, b in zip(arr[k], v)]
                    else:
                        tot[k] += v
        print(f"{kind} {suf}: baseline tasks {len(base)} sets identical {same} differ {bad} missing {len(miss)} {miss[:6]}")
        if tot:
            print("   counters", dict(tot))
            for k, v in arr.items():
                print("   ", k, v)
