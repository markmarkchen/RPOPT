import glob, os
S = "/scratch/negishi/hsuhsing/structure_work"
RL = "mplcp,mplcp#2,graph,combinatorial_graph,parametric_daqp,combinatorial"
ML = "mplcp,mplcp#2,combinatorial,graph,combinatorial_graph"
rows, feat = [], []
for f in sorted(glob.glob(f"{S}/sw_prob/*.json")):
    n = os.path.basename(f)[:-5]
    feat.append(f"{n} {f}")
    for a in range(3):
        rows.append(f"{n} {f} {a} {RL}")
open(f"{S}/man_rand.txt", "w").write("\n".join(rows) + "\n")
open(f"{S}/man_rand_feat.txt", "w").write("\n".join(feat) + "\n")
rows = []
for ln in open(f"{S}/manifest.txt"):
    n, f = ln.split()
    if n.startswith("masses"):
        for a in range(3):
            rows.append(f"{n} {f} {a} {ML}")
open(f"{S}/man_masses.txt", "w").write("\n".join(rows) + "\n")
rows, feat = [], []
for f in sorted(glob.glob(f"{S}/inj_prob/*.json")):
    n = os.path.basename(f)[:-5]
    feat.append(f"{n} {f}")
    lab = ML if n.startswith("masses") else RL.replace(",combinatorial", "") if False else ("mplcp,mplcp#2,graph,combinatorial_graph,parametric_daqp")
    for a in range(3):
        rows.append(f"{n} {f} {a} {lab}")
open(f"{S}/man_inj.txt", "w").write("\n".join(rows) + "\n")
open(f"{S}/man_inj_feat.txt", "w").write("\n".join(feat) + "\n")
