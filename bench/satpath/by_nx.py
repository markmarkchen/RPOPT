#!/usr/bin/env python3
"""by_nx.py <out/gate_dir> <mode dir>: satpath counters of the synthetic problems summed by nx (name sat_x<nx>_...), and of the gate set in total."""
import glob, os, re, collections
import sys
d, md = sys.argv[1], sys.argv[2]
agg = collections.defaultdict(collections.Counter)
tot_regions = collections.Counter()
for f in sorted(glob.glob(f"{d}/hash_{md}/*.err")):
    n = os.path.basename(f)[:-4]
    t = open(f).read()
    m = re.search(r"satpath SatStats \{(.*?)\}\s*$", t, re.M)
    if not m:
        continue
    s = {k: int(v) for k, v in re.findall(r"(\w+): (\d+)", m.group(1))}
    out = open(f[:-4] + ".out").read()
    r = int(re.search(r"regions (\d+)", out).group(1))
    t0 = float(re.search(r"solve_s ([0-9.]+)", open(f"{d}/hash_m0/{n}.out").read()).group(1))
    key = "gate"
    mm = re.match(r"sat_x(\d+)_t(\d+)_s\d+_i(\d+)", n)
    if mm:
        key = f"nx={mm.group(1)} ill={'yes' if int(mm.group(3)) else 'no'}"
    c = agg[key]
    c.update(s)
    c["regions"] += r
    c["problems"] += 1
    c["solve_ms_m0"] += int(t0 * 1000)
for k in sorted(agg, key=lambda s: (s == "gate", s)):
    c = agg[k]
    sat = c["regions_sat"]
    print(k, "problems", c["problems"], "regions", c["regions"], "seen", c["regions_seen"], "sat", sat, f"({100.0 * sat / max(1, c['regions']):.0f}% of regions)", "cert", c["facets_cert"],
          "fallback", c["facets_fallback"], "off", c["off_singular"] + c["off_cond"] + c["off_rho"], "factor_ms", c["ns_factor"] // 10**6, "solve_ms", c["ns_solve"] // 10**6, "solve_total_ms_m0", c["solve_ms_m0"],
          f"overhead_share {100.0 * (c['ns_factor'] + c['ns_solve']) / 1e6 / max(1, c['solve_ms_m0']):.1f}%")
