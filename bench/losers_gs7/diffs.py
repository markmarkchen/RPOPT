#!/usr/bin/env python3
"""Function-level Ir difference mplcp minus winner. Usage: diffs.py <raw dir> <problem> <winner> [n]
Prints the functions with the largest positive and negative Ir/solve difference (functions renamed by inlining are separate rows)."""
import sys
sys.argv, args = sys.argv[:1], sys.argv[1:]
sys.argv = ["analyze"] + [args[0], "/dev/null"]
import importlib.util, os
spec = importlib.util.spec_from_file_location("analyze", os.path.join(os.path.dirname(os.path.abspath(__file__)), "analyze.py"))
A = importlib.util.module_from_spec(spec)
spec.loader.exec_module(A)
raw, prob, win = args[0], args[1], args[2]
n = int(args[3]) if len(args) > 3 else 14
def load(alg):
    t, fn = A.parse(f"{raw}/cg/{prob}.{alg}.self.txt")
    k = int(open(f"{raw}/cg/{prob}.{alg}.nsolves").read())
    return {name: c["Ir"] / k for name, c in fn.items()}, t["Ir"] / k
m, tm = load("mplcp")
w, tw = load(win)
rows = sorted(((m.get(k, 0) - w.get(k, 0), k) for k in set(m) | set(w)), key=lambda x: x[0])
print(f"{prob}: mplcp {tm/1e3:.0f}k, {win} {tw/1e3:.0f}k, diff {(tm-tw)/1e3:.0f}k")
print(" mplcp larger:")
for d, k in rows[::-1][:n]:
    print(f"  {d/1e3:9.1f}k  (m {m.get(k,0)/1e3:.1f}k, w {w.get(k,0)/1e3:.1f}k) {k[:100]}")
print(" winner larger:")
for d, k in rows[:n]:
    print(f"  {d/1e3:9.1f}k  (m {m.get(k,0)/1e3:.1f}k, w {w.get(k,0)/1e3:.1f}k) {k[:100]}")
