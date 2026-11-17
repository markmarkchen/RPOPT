#!/usr/bin/env python3
# time_task.py <problem> <alt> <reps> <entryA> <entryB>
# entry = <alg letter m|g|c|d>:<dep 0|1>:<variant>[#tag]; variant file = $PROB/<problem>__<variant>.json.
# Runs the two entries once each (alg_time, `reps` timed solves after one warm-up) in an order shuffled by (problem, alt, entries),
# writes out/<problem>.<alt>.<A>__<B>.json with the medians in ms, the node and its load. Skips when the output exists.
import json, os, random, socket, subprocess, sys, zlib
H = os.path.expanduser("~/rpopt/dd")
prob, alt, reps, ea, eb = sys.argv[1:6]
ALG = {"m": "mplcp", "g": "combinatorial_graph", "c": "combinatorial", "d": "parametric_daqp"}
os.makedirs(f"{H}/out", exist_ok=True)
tag = f"{ea}__{eb}".replace(":", "-")
outf = f"{H}/out/{prob}.{alt}.{tag}.json"
if os.path.exists(outf):
    print("skip")
    sys.exit(0)


def run(e):
    a, dep, var = e.split("#")[0].split(":")
    env = dict(os.environ, RAYON_NUM_THREADS="1", RPOPT_DEP_ROWS=dep)
    f = f"{H}/prob/{prob}__{var}.json"
    try:
        r = subprocess.run([f"{H}/bin/alg_time_" + os.environ.get("BSUF", "rel3") + "", ALG[a], reps, f], stdout=subprocess.PIPE, stderr=subprocess.PIPE, universal_newlines=True, env=env, timeout=240)
        out = r.stdout.split()
        dr = [l for l in r.stderr.splitlines() if l.startswith("DEPROWS")]
        return {"ms": float(out[3]), "regions": int(out[2]), "dep": dr[0][:200] if dr else None}
    except subprocess.TimeoutExpired:
        return {"ms": None, "regions": 0, "dep": "timeout"}


order = [ea, eb]
random.Random(zlib.crc32(f"{prob}{alt}{ea}{eb}".encode())).shuffle(order)
load0 = os.getloadavg()[0]
res = {}
for e in order:
    res[e] = run(e)
rec = {"problem": prob, "alt": int(alt), "reps": int(reps), "entries": [ea, eb], "order": order, "res": res, "node": socket.gethostname().split(".")[0], "load0": load0, "load1": os.getloadavg()[0]}
json.dump(rec, open(outf + ".tmp", "w"))
os.rename(outf + ".tmp", outf)
print(json.dumps(rec)[:300])
