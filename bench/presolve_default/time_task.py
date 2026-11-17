#!/usr/bin/env python3
# time_task2.py <problem> <alt> <reps|auto> <entries comma list> <problem.json>
# entry = <alg letter>:<dep 0|1>[#tag]; letters m mplcp, g graph, c combinatorial, d parametric_daqp, h combinatorial_graph, e geometric.
# reps auto: calibrate with one mplcp run (1 timed solve after the warm-up), then 301 / 51 / 7 / 3 / 1 timed solves for < 0.4 ms / < 4 ms / < 1 s / < 5 s / more.
# Runs every entry once (alg_time, shuffled order by (problem, alt, entries)) and writes out2/<problem>.<alt>.<entries>.json. Skips when the output exists.
import json, os, random, socket, subprocess, sys, zlib
H = os.path.expanduser("~/rpopt/pd")
prob, alt, reps, ents, path = sys.argv[1:6]
entries = ents.split(",")
ALG = {"m": "mplcp", "g": "graph", "c": "combinatorial", "d": "parametric_daqp", "h": "combinatorial_graph", "e": "geometric"}
OUTD = os.environ.get("OUT2", "out_time")
os.makedirs(f"{H}/{OUTD}", exist_ok=True)
outf = f"{H}/{OUTD}/{prob}.{alt}.{ents.replace(':', '-')}.json"
if os.path.exists(outf):
    print("skip")
    sys.exit(0)
BIN = f"{H}/bin/alg_time_" + os.environ.get("BSUF", "pd")
TO = 270


def run(e, reps):
    a, dep = e.split("#")[0].split(":")
    env = dict(os.environ, RAYON_NUM_THREADS="1", RPOPT_DEP_ROWS=dep, RPOPT_DEP_EPS="1e-8")
    try:
        r = subprocess.run([BIN, ALG[a], str(reps), path], stdout=subprocess.PIPE, stderr=subprocess.PIPE, universal_newlines=True, env=env, timeout=TO)
        out = r.stdout.split()
        dr = [l for l in r.stderr.splitlines() if l.startswith("DEPROWS")]
        return {"ms": float(out[3]), "regions": int(out[2]), "load_ms": float(out[5]), "presolve_ms": float(out[7]), "dep": dr[0][:60] if dr else None}
    except Exception as ex:
        return {"ms": None, "regions": 0, "dep": "fail %s" % type(ex).__name__}


if reps == "auto":
    t0 = run("m:0", 1)["ms"]
    if t0 is None:
        reps = 1
    else:
        reps = 301 if t0 < 0.4 else 51 if t0 < 4 else 7 if t0 < 1000 else 3 if t0 < 5000 else 1
reps = int(reps)
order = entries[:]
random.Random(zlib.crc32(f"{prob}{alt}{ents}".encode())).shuffle(order)
load0 = os.getloadavg()[0]
res = {e: run(e, reps) for e in order}
rec = {"problem": prob, "alt": int(alt), "reps": reps, "entries": entries, "order": order, "res": res, "node": socket.gethostname().split(".")[0], "load0": load0, "load1": os.getloadavg()[0]}
json.dump(rec, open(outf + ".tmp", "w"))
os.rename(outf + ".tmp", outf)
print(json.dumps(rec)[:300])
