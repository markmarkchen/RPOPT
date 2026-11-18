#!/usr/bin/env python3
"""mk_small.py <dir>: writes manifest_lpc.txt (lp_census: problem, label) and manifest_hw.txt (hw_profile: problem, reps, label) into <dir>."""
import sys
P = "/home/hsuhsing/rpopt/gs8/src/bench/problems_large"
d = sys.argv[1]
with open(d + "/manifest_lpc.txt", "w") as f:
    for n in ["masses4_N3", "pop_005", "pop_021", "pop_032", "pop_061", "rand_t10_x5_m20_s1"]:
        for l in ["main", "0", "1", "3"]:
            f.write(f"{P}/{n}.json {l}\n")
with open(d + "/manifest_hw.txt", "w") as f:
    for n in ["masses4_N3", "pop_005", "pop_032", "pop_061"]:
        for l in ["main", "0", "1", "3"]:
            f.write(f"{P}/{n}.json 3 {l}\n")
