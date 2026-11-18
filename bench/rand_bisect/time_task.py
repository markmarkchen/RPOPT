#!/usr/bin/env python3
# time_task.py <problem path> <reps> <alt>
# One task = one problem, one alternation. Runs alg_time once (reps solves in-process, median reported) per label in shuffled order:
# A, A#2 (A/A partner), A2, B, C, D, D_noskip (D, MPLCP_CHAIN_SKIP_T=0), D_nothin (D, MPLCP_CHAIN_THIN=0).
import json, os, random, socket, subprocess, sys, zlib
H = os.path.expanduser("~/rpopt/bisect-rand")
f, reps, alt = sys.argv[1:4]
name = os.path.basename(f)[:-5]
labels = ["A", "A#2", "A2", "B", "C", "D", "D_noskip", "D_nothin"]
extra = {"D_noskip": {"MPLCP_CHAIN_SKIP_T": "0"}, "D_nothin": {"MPLCP_CHAIN_THIN": "0"}}
order = labels[:]
random.Random(zlib.crc32(f"{name}{alt}".encode())).shuffle(order)
load0 = os.getloadavg()[0]
times, regions = {}, {}
for lab in order:
    b = lab.split("#")[0].split("_")[0]
    env = dict(os.environ, RAYON_NUM_THREADS="1", **extra.get(lab, {}))
    out = subprocess.run([f"{H}/bin/alg_time_{b}", "mplcp", reps, f], stdout=subprocess.PIPE, universal_newlines=True, env=env).stdout.split()
    times[lab] = float(out[3]); regions[lab] = out[2]
od = f"{H}/out/time"
os.makedirs(od, exist_ok=True)
rec = {"name": name, "alt": int(alt), "reps": int(reps), "order": order, "times": times, "regions": regions,
       "node": socket.gethostname().split(".")[0], "load0": load0, "load1": os.getloadavg()[0]}
with open(f"{od}/{name}.{alt}.json", "w") as fh:
    json.dump(rec, fh)
print(json.dumps(rec)[:400])
