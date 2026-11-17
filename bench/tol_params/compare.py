"""Default-identity check: main against tol outputs of region_hash (hash_task.sbatch) and walk_scale (ws_task.sbatch).
usage: python3 compare.py <out root> [<baseline tag> <candidate tag>]   prints per set: compared, identical, differing, missing; and every difference."""
import os, re, sys, filecmp

root = sys.argv[1]
A, B = (sys.argv[2], sys.argv[3]) if len(sys.argv) > 3 else ("main", "tol")  # baseline and candidate tags
SKIP = {"solve_s", "rss_peak_mb", "peak_parents", "peak_parent_mb", "tab_bytes"}


def fields(path):
    """the `<name> <alg> regions N facet_rows R hash H sets S` line (the other lines carry timings and counters of the run)"""
    for line in open(path):
        t = line.split()
        if len(t) > 9 and t[2] == "regions" and t[4] == "facet_rows" and t[6] == "hash":
            return (t[3], t[5], t[7], t[9])
    return None


def same_bytes(a, b):
    return os.path.exists(a) and os.path.exists(b) and filecmp.cmp(a, b, shallow=False)


for alg in sorted(os.listdir(root)):
    if alg in ("ws", "tests", "sv", "time"):
        continue
    m, t = f"{root}/{alg}/{A}", f"{root}/{alg}/{B}"
    if not (os.path.isdir(m) and os.path.isdir(t)):
        continue
    names = sorted(f[:-4] for f in os.listdir(t) if f.endswith(".out"))
    bad, miss = [], []
    for n in names:
        if not os.path.exists(f"{m}/{n}.out"):
            miss.append(n)
            continue
        if fields(f"{m}/{n}.out") != fields(f"{t}/{n}.out") or not same_bytes(f"{m}/{n}.sets", f"{t}/{n}.sets"):
            bad.append(n)
    print(f"{alg}: tol {len(names)}, main missing {len(miss)}, identical {len(names) - len(bad) - len(miss)}, differing {len(bad)} {bad} {miss}")

m, t = f"{root}/ws/{A}", f"{root}/ws/{B}"
if os.path.isdir(t):
    names = sorted(f[:-4] for f in os.listdir(t) if f.endswith(".res"))
    bad = []
    for n in names:
        rm, rt = f"{m}/{n}.res", f"{t}/{n}.res"
        strip = lambda p: re.sub(r"solve_s [0-9.]+", "", open(p).read()) if os.path.exists(p) else None
        if strip(rm) != strip(rt) or not same_bytes(f"{m}/{n}.sets", f"{t}/{n}.sets"):
            bad.append(n)
    print(f"ws: tol {len(names)}, identical {len(names) - len(bad)}, differing {len(bad)} {bad}")
