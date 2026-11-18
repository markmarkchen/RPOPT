#!/usr/bin/env python3
# time_task.py <problem path> <reps> <alt> <labels>
# labels: comma list of "<main|bits>[#k]": main = alg_time of main (7e720e6e), bits = alg_time of the branch with MPLCP_ROWLP=bits;
# "#k" marks a second copy (the A/A partner). One task = one problem, one alternation, one set of labels (a pair, or a triple for short problems);
# each label runs alg_time once (reps solves) in shuffled order (reversed on odd alternations for a pair), so the binaries share a node and a moment.
import json, os, random, socket, subprocess, sys, zlib
H = os.path.expanduser("~/rpopt/rowlp-p1")
f, reps, alt, lab_s = sys.argv[1:5]
labels = lab_s.split(",")
name = os.path.basename(f)[:-5]
order = labels[:]
random.Random(zlib.crc32(f"{name}{alt}{lab_s}".encode())).shuffle(order)
if len(order) == 2 and int(alt) % 2 == 1:
    order.reverse()
load0 = os.getloadavg()[0]
times, regions = {}, {}
for lab in order:
    b = lab.split("#")[0]
    env = dict(os.environ, RAYON_NUM_THREADS="1")
    env.pop("MPLCP_ROWLP", None); env.pop("MPLCP_ROWLP_MIN", None)
    if b == "main":
        exe = f"{H}/bin/alg_time_main"
    else:
        exe = f"{H}/bin/alg_time_br"
        bits, _, mn = b.partition("m"); env["MPLCP_ROWLP"] = bits
        if mn:
            env["MPLCP_ROWLP_MIN"] = mn
    out = subprocess.run([exe, "mplcp", reps, f], stdout=subprocess.PIPE, universal_newlines=True, env=env).stdout.split()
    times[lab] = float(out[3]); regions[lab] = out[2]
od = f"{H}/out/time"
os.makedirs(od, exist_ok=True)
rec = {"name": name, "alt": int(alt), "labels": lab_s, "reps": int(reps), "order": order, "times": times, "regions": regions,
       "node": socket.gethostname().split(".")[0], "load0": load0, "load1": os.getloadavg()[0]}
with open(f"{od}/{name}.{alt}.{lab_s.replace('#','b').replace(',','_')}.json", "w") as fh:
    json.dump(rec, fh)
print(json.dumps(rec)[:300])
