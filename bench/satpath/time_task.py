#!/usr/bin/env python3
# time_task.py <suffix> <problem path> <reps> <alt> <labels>   labels: comma list of "<mode>[#k]" (MPLCP_SATPATH value; "0#2" = second copy of mode 0, the A/A partner)
# One task = one problem, one alternation; each label runs alg_time once in shuffled order (reversed on odd alternations for a pair).
import json, os, random, socket, subprocess, sys, zlib
H = os.path.expanduser("~/rpopt/sp")
suffix, f, reps, alt, lab_s = sys.argv[1:6]
labels = lab_s.split(",")
name = os.path.basename(f)[:-5]
order = labels[:]
random.Random(zlib.crc32(f"{name}{alt}{lab_s}".encode())).shuffle(order)
if len(order) == 2 and int(alt) % 2 == 1:
    order.reverse()
load0 = os.getloadavg()[0]
times, regions = {}, {}
for lab in order:
    base = lab.split("#")[0].split(":")   # "<mode>[:<stage2 mask>]"
    env = dict(os.environ, RAYON_NUM_THREADS="1", MPLCP_SATPATH=base[0], MPLCP_SATSTAGE2=base[1] if len(base) > 1 else "0")
    out = subprocess.run([f"{H}/bin/alg_time_{suffix}", "mplcp", reps, f], stdout=subprocess.PIPE, universal_newlines=True, env=env).stdout.split()
    times[lab] = float(out[3]); regions[lab] = out[2]
od = f"{H}/out/time_{suffix}"
os.makedirs(od, exist_ok=True)
rec = {"name": name, "alt": int(alt), "labels": lab_s, "order": order, "times": times, "regions": regions,
       "node": socket.gethostname().split(".")[0], "load0": load0, "load1": os.getloadavg()[0]}
with open(f"{od}/{name}.{alt}.{lab_s.replace('#','b')}.json", "w") as fh:
    json.dump(rec, fh)
print(json.dumps(rec)[:300])
