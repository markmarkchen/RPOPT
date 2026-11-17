#!/usr/bin/env python3
"""mk_time.py <best bits>: timing manifest (stdout) from the main gate run's solve_s (out/gate/hash_main/<name>.out).
Short problems (< 5 s): one task per (problem, alternation) with labels main,main#2,<bits>, reps so that a label takes about 2 s, 7 alternations.
Long problems (>= 5 s): one task per (problem, alternation, pair): pairs "main,<bits>" and "main,main#2", 2 solves each, 5 alternations."""
import os, re, sys
H = os.path.expanduser("~/rpopt/chain-thin")
bits = sys.argv[1]
B = "/home/hsuhsing/rpopt/mplcp-build-speed/base/ppopt_rs/bench/problems_large"
AB = "/home/hsuhsing/rpopt/mplcp-build-speed/ab_prob"
probs = {n: f"{B}/{n}.json" for n in ["masses5_N3", "masses4_N4", "masses4_N2", "pop_014", "pop_009", "pop_097", "rand_t8_x5_m20_s1"]}
probs.update({n: f"{AB}/{n}.json" for n in ["masses4_N3", "masses5_N2", "masses3_N4"]})
def solve_s(n):
    return float(re.search(r"solve_s ([0-9.]+)", open(f"{H}/out/gate/hash_main/{n}.out").read()).group(1))
for n, f in probs.items():
    s = max(solve_s(n), 1e-4)
    if s >= 5:
        for a in range(5):
            print(f"{f} 2 {a} main,{bits}")
            print(f"{f} 2 {a} main,main#2")
    else:
        reps = 1 if s > 3 else max(1, min(300, round(2.0 / s)))
        for a in range(7):
            print(f"{f} {reps} {a} main,main#2,{bits}")
