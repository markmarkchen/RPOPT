#!/usr/bin/env python3
# ab_task.py <outdir> <binA> <binB> <label> <problem.json> <reps> <alt>
# One 1-CPU task: runs alg_time (mplcp, serial) of binary A, binary A again ("A2") and binary B once each, in an
# order shuffled by (label, problem, alt), and writes one JSON with the three medians. ratio A2/A is the A/A
# noise, B/A the A/B effect. Used to check that the `ab` profile gives the same A/B ratio as `release`.
import json, os, random, socket, subprocess, sys, zlib
out, a, b, label, f, reps, alt = sys.argv[1:8]
name = os.path.basename(f)[:-5]
bins = {"A": a, "A2": a, "B": b}
order = list(bins)
random.Random(zlib.crc32(f"{label}{name}{alt}".encode())).shuffle(order)
env = dict(os.environ, RAYON_NUM_THREADS="1")
load0 = os.getloadavg()[0]
t = {}
for k in order:
    r = subprocess.run([bins[k], "mplcp", reps, f], stdout=subprocess.PIPE, universal_newlines=True, env=env).stdout.split()
    t[k] = float(r[3]); regions = r[2]
rec = {"label": label, "name": name, "alt": int(alt), "order": order, "ms": t, "regions": regions,
       "AA": t["A2"] / t["A"], "AB": t["B"] / t["A"], "node": socket.gethostname().split(".")[0],
       "load0": load0, "load1": os.getloadavg()[0]}
os.makedirs(out, exist_ok=True)
with open(f"{out}/{label}.{name}.{alt}.json", "w") as fh:
    json.dump(rec, fh)
print(json.dumps(rec))
