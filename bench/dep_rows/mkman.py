#!/usr/bin/env python3
# writes manifest_time.txt, manifest_cens.txt, manifest_det.txt in the current directory
P = {"pop_014": 15, "pop_009": 15, "pop_021": 5, "rand_t8_x5_m20_s1": 5, "masses4_N3": 1}
pairs = [("m:0:base", "m:0:base#2"), ("m:0:combo1", "m:0:base"), ("m:0:combo1", "m:1:combo1"), ("m:1:combo1", "m:0:base"), ("m:1:base", "m:0:base"),
         ("m:0:base", "g:0:base"), ("m:0:combo1", "g:0:combo1"), ("g:0:combo1", "g:1:combo1"), ("m:0:base", "c:0:base"), ("m:0:combo1", "c:0:combo1"),
         ("m:0:base", "d:0:base"), ("m:0:combo1", "d:0:combo1")]
L = []
for p, r in P.items():
    na = 3 if p.startswith("masses") else 5
    for a in range(na):
        for x, y in pairs:
            L.append(f"{p} {a} {r} {x} {y}")
open("manifest_time.txt", "w").write("\n".join(L) + "\n")
print(len(L))
C = [f"{p} {v} {d}" for p in P for v in ["base", "combo1"] for d in [0, 1]]
open("manifest_cens.txt", "w").write("\n".join(C) + "\n")
D = [l.split()[:2] for l in open("../multirow/manifest_sets.txt")]
open("manifest_det.txt", "w").write("\n".join(f"{a} {b}" for a, b in D) + "\n")
print(len(D))
