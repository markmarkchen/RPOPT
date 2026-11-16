#!/usr/bin/env python3
# sweep_task.py <name> <file> <alt> <labels comma list>
import json, os, random, socket, subprocess, sys, zlib
S = "/scratch/negishi/hsuhsing/structure_work"
name, f, alt, lab_s = sys.argv[1:5]
od = os.environ.get("OUTD", "sw")
D = f"{S}/out/{od}"
os.makedirs(D, exist_ok=True)
outf = f"{D}/{name}.{alt}.json"
if os.path.exists(outf):
    print("skip")
    sys.exit(0)
labels = lab_s.split(",")
env = dict(os.environ, RAYON_NUM_THREADS="1")


def run(lab, reps, timeout):
    try:
        out = subprocess.run([f"{S}/{os.environ.get('BINDIR', 'bin')}/alg_time", lab.split("#")[0], str(reps), f], stdout=subprocess.PIPE,
                             universal_newlines=True, env=env, timeout=timeout).stdout.split()
        return float(out[3]), int(out[2])
    except subprocess.TimeoutExpired:
        return float("inf"), 0


t0, r0 = run("mplcp", 1, 3600)
reps = 31 if t0 < 4 else 15 if t0 < 100 else 7 if t0 < 1000 else 3 if t0 < 5000 else 1
timeout = max(120, 12 * t0 / 1e3 * (reps + 1))
order = labels[:]
random.Random(zlib.crc32(f"{name}{alt}".encode())).shuffle(order)
load0 = os.getloadavg()[0]
times, regions = {}, {}
for lab in order:
    t, r = run(lab, reps, timeout)
    times[lab] = t if t != float("inf") else None
    regions[lab] = r
rec = {"name": name, "alt": int(alt), "order": order, "times": times, "regions": regions, "reps": reps, "cal_ms": t0,
       "node": socket.gethostname().split(".")[0], "load0": load0, "load1": os.getloadavg()[0]}
json.dump(rec, open(outf + ".tmp", "w"))
os.rename(outf + ".tmp", outf)
print(json.dumps(rec)[:300])
