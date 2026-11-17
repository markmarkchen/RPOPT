#!/usr/bin/env python3
"""mk_time.py: writes manifest_time.txt (problem reps alt labels), manifest_cg.txt (problem mode) and manifest_sv_*.txt on the cluster.
Reps are chosen from the mode-0 solve time of the gate run so that a label takes about 2 s (1 rep above 3 s)."""
import glob, os, re
H = os.path.expanduser("~/rpopt/sp")
B = "/home/hsuhsing/rpopt/mplcp-build-speed/base/ppopt_rs/bench/problems_large"
AB = "/home/hsuhsing/rpopt/mplcp-build-speed/ab_prob"
probs = {n: f"{B}/{n}.json" for n in ["pop_014", "pop_081", "pop_059", "pop_009", "pop_021", "pop_047", "masses4_N4", "masses5_N3"]}
probs.update({n: f"{AB}/{n}.json" for n in ["masses4_N3", "rand_t6_x5_m20_s0"]})
for f in sorted(glob.glob(f"{H}/probs/*.json")):
    probs[os.path.basename(f)[:-5]] = f
def solve_s(n):
    try:
        return float(re.search(r"solve_s ([0-9.]+)", open(f"{H}/out/gate_sp/hash_m0/{n}.out").read()).group(1))
    except Exception:
        return 1.0
rows = []
for n, f in probs.items():
    s = max(solve_s(n), 1e-4)
    reps = 1 if s > 3 else max(1, min(300, round(2.0 / s)))
    alts = 5 if s < 3 else 5
    for a in range(alts):
        rows.append(f"{f} {reps} {a} 0,0#2,1")
open(f"{H}/src/bench/satpath/manifest_time.txt", "w").write("\n".join(rows) + "\n")
print(len(rows), "timing tasks")
cg = []
for n in ["pop_014", "pop_081", "pop_059", "pop_009", "pop_021", "masses4_N3", "rand_t6_x5_m20_s0", "pop_047"]:
    for m in (0, 1):
        cg.append(f"{probs[n]} {m}")
for n in [k for k in probs if k.startswith("sat_") and solve_s(k) < 2.0 and not k.startswith("sat_x32_t3")]:
    for m in (0, 1):
        cg.append(f"{probs[n]} {m}")
open(f"{H}/src/bench/satpath/manifest_cg.txt", "w").write("\n".join(cg) + "\n")
print(len(cg), "callgrind tasks")
sv = "/scratch/negishi/hsuhsing/num-scale/problems/pop_047.json"
lines = [l.split() for l in open(f"{H}/src/bench/scale_gate/man_var.txt") if "pop_047" in l]
open(f"{H}/src/bench/satpath/manifest_sv_base.txt", "w").write(f"{sv} base\n")
open(f"{H}/src/bench/satpath/manifest_sv_var.txt", "w").write("\n".join(f"{p} {v}" for p, v in lines) + "\n")
print(len(lines), "sv variants")
