#!/usr/bin/env python3
# time_task.py <newbindir> <name> <dir> <reps> <alt> <labels comma list>   (env OLDBIN = dir with alg_time of gs8 commit 099a51eb)
# goal status 9: the goal-status-8 task. Labels: algorithm names; "mplcp#2" = second copy of the new mplcp (A/A);
# "mplcp@old" = mplcp from the OLD binary (099a51eb); every other label runs from the new binary. alg_time prints
#   name algorithm regions solve_ms load_ms <L> presolve_ms <P>
import json, os, random, socket, subprocess, sys, zlib
H = os.path.expanduser("~/rpopt/gs9")
bindir, name, d, reps, alt, lab_s = sys.argv[1:7]
oldbin = os.environ["OLDBIN"]
labels = lab_s.split(",")
f = f"{H}/src/bench/{d}/{name}.json"
if not os.path.exists(f):
    f = os.path.expanduser(f"~/rpopt/mplcp-build-speed/ab_prob/{name}.json")
env = dict(os.environ, RAYON_NUM_THREADS="1")
order = labels[:]
random.Random(zlib.crc32(f"{name}{'' if len(labels) == 2 else alt}{lab_s}".encode())).shuffle(order)
# a two-label pair reverses its order on odd alternations; the base shuffle does not depend on alt (gs7 fix)
if len(order) == 2 and int(alt) % 2 == 1:
    order.reverse()
load0 = os.getloadavg()[0]
times, regions, loads, pres = {}, {}, {}, {}
for lab in order:
    b = oldbin if lab == "mplcp@old" else bindir
    alg = lab.split("#")[0].split("@")[0]
    out = subprocess.run([f"{b}/alg_time", alg, reps, f], stdout=subprocess.PIPE, universal_newlines=True, env=env).stdout
    t = out.split()
    times[lab] = float(t[3]); regions[lab] = t[2]; loads[lab] = float(t[5]); pres[lab] = float(t[7])
od = f"{H}/time_out"
os.makedirs(od, exist_ok=True)
rec = {"name": name, "alt": int(alt), "labels": lab_s, "order": order, "times": times, "load_ms": loads, "presolve_ms": pres, "regions": regions,
       "node": socket.gethostname().split(".")[0], "load0": load0, "load1": os.getloadavg()[0]}
with open(f"{od}/{name}.{alt}.{lab_s}.json", "w") as fh:
    json.dump(rec, fh)
print(json.dumps(rec)[:300])
