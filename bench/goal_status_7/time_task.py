#!/usr/bin/env python3
# time_task.py <bindir> <name> <dir> <reps> <alt> <labels comma list>   (labels: algorithm names; "mplcp#2" = second copy)
# goal status 7 (copy of goal status 6; paths changed): the goal-status-5 task, keeping the load and presolve fields of alg_time. alg_time prints
#   name algorithm regions solve_ms load_ms <L> presolve_ms <P>
# solve_ms = median timed solve; load_ms = one program construction (JSON, rows, presolve);
# presolve_ms = presolve added to a load (median of 7 on/off pairs).
import json, os, random, socket, subprocess, sys, zlib
H = os.path.expanduser("~/rpopt/gs7")
bindir, name, d, reps, alt, lab_s = sys.argv[1:7]
labels = lab_s.split(",")
f = f"{H}/src/bench/{d}/{name}.json"
if not os.path.exists(f):
    f = os.path.expanduser(f"~/rpopt/mplcp-build-speed/ab_prob/{name}.json")
env = dict(os.environ, RAYON_NUM_THREADS="1")
order = labels[:]
random.Random(zlib.crc32(f"{name}{'' if len(labels) == 2 else alt}{lab_s}".encode())).shuffle(order)
# alternate the order of a two-label pair by the parity of alt; the seed has no alt, so the base order is the same in every alternation and the reversal balances it (the gs7 run itself seeded with alt: 12 of 27 pair groups kept one order)
if len(order) == 2 and int(alt) % 2 == 1:
    order.reverse()
load0 = os.getloadavg()[0]
times, regions, loads, pres = {}, {}, {}, {}
for lab in order:
    out = subprocess.run([f"{bindir}/alg_time", lab.split("#")[0], reps, f], stdout=subprocess.PIPE, universal_newlines=True, env=env).stdout
    t = out.split()
    times[lab] = float(t[3]); regions[lab] = t[2]; loads[lab] = float(t[5]); pres[lab] = float(t[7])
od = f"{H}/time_out"
os.makedirs(od, exist_ok=True)
rec = {"name": name, "alt": int(alt), "labels": lab_s, "order": order, "times": times, "load_ms": loads, "presolve_ms": pres, "regions": regions,
       "node": socket.gethostname().split(".")[0], "load0": load0, "load1": os.getloadavg()[0]}
with open(f"{od}/{name}.{alt}.{lab_s}.json", "w") as fh:
    json.dump(rec, fh)
print(json.dumps(rec)[:300])
