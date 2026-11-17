#!/usr/bin/env python3
"""gate_cmp.py <out/gate_sp>: sorted sets of mode 0 against modes 1, 2, 3 per kind; satpath counters summed per problem class; solve_s of the hash runs."""
import glob, os, re, sys, collections
d = sys.argv[1]
def stats(err):
    try:
        t = open(err).read()
    except OSError:
        return None
    m = re.search(r"satpath SatStats \{(.*?)\}", t)
    if not m:
        return None
    return {k: int(v) for k, v in re.findall(r"(\w+): (\d+)", m.group(1))}
def solve_s(out):
    try:
        m = re.search(r"solve_s ([0-9.]+)", open(out).read())
        return float(m.group(1)) if m else None
    except OSError:
        return None
for kind in ("hash", "ws"):
    base = {os.path.basename(f)[:-4]: f for f in glob.glob(f"{d}/{kind}_m0/*.out")}
    for mode in (1, 2, 3):
        same, bad, miss = 0, [], []
        for n, f in sorted(base.items()):
            g = f"{d}/{kind}_m{mode}/{n}.out"
            if not os.path.exists(g):
                miss.append(n)
                continue
            if open(f[:-4] + ".sets").read() == open(g[:-4] + ".sets").read():
                same += 1
            else:
                bad.append(n)
        print(f"{kind} mode {mode}: {len(base)} baseline tasks, sets identical {same}, differ {bad}, missing {len(miss)} {miss[:8]}")
# counters and timing, hash kind, mode 1 (mode 3 for the ws/syn comparison is above)
tot = collections.Counter()
rows = []
for f in sorted(glob.glob(f"{d}/hash_m1/*.out")):
    n = os.path.basename(f)[:-4]
    s = stats(f[:-4] + ".err")
    if not s:
        continue
    t0, t1 = solve_s(f"{d}/hash_m0/{n}.out"), solve_s(f)
    rows.append((n, s, t0, t1))
    tot.update(s)
print("TOTAL mode 1", dict(tot))
for n, s, t0, t1 in rows:
    if n.startswith("sat_") or s["regions_sat"] > 0 and (t0 or 0) > 1.0:
        print(n, "seen", s["regions_seen"], "sat", s["regions_sat"], "lu", s["regions_lu"], "off(s/c/r)", s["off_singular"], s["off_cond"], s["off_rho"],
              "cert", s["facets_cert"], "fallback", s["facets_fallback"], "zero_rule", s["zero_by_rule"], "ms_factor", round(s["ns_factor"] / 1e6, 1), "ms_solve", round(s["ns_solve"] / 1e6, 1),
              "solve_s m0/m1", t0, t1)
tot2 = collections.Counter()
for f in sorted(glob.glob(f"{d}/hash_m2/*.err")) + sorted(glob.glob(f"{d}/ws_m2/*.err")):
    s = stats(f)
    if s:
        tot2.update(s)
print("TOTAL mode 2 (audit)", dict(tot2))
