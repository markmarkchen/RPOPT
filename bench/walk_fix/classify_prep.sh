#!/bin/bash
# Runs on the login node (file lists only, no compute): writes the diff files of masses4_N5 and builds the classification manifest, then submits it.
set -euo pipefail
P=$HOME/rpopt/walk-fix
cd "$P"
python3 - <<'PY'
import os
out = os.path.expanduser("~/rpopt/walk-fix/out")
def sets(p):
    return set(l for l in open(p).read().split("\n") if l)
b = sets(out + "/gate_main/masses4_N5.sets")
s = sets(out + "/gate_t4/masses4_N5.sets")
os.makedirs(out + "/diffs_big", exist_ok=True)
open(out + "/diffs_big/masses4_N5.gained.txt", "w").write("".join(x + "\n" for x in sorted(s - b)))
open(out + "/diffs_big/masses4_N5.lost.txt", "w").write("".join(x + "\n" for x in sorted(b - s)))
print(len(s - b), len(b - s))
PY
G=$(grep masses4_N5 scripts/gate_big_list.txt | cut -d" " -f2)
N7=$(grep masses3_N7 scripts/gate_main_list.txt | cut -d" " -f2)
{
  echo "$N7 $P/out/diffs4/masses3_N7.lost.txt"
  echo "$G $P/out/diffs_big/masses4_N5.gained.txt"
  echo "$G $P/out/diffs_big/masses4_N5.lost.txt"
  for f in $P/out/diffs_scale/*.txt; do
    b=$(basename "$f")
    pr=${b%%.*}
    echo "$P/probs/$pr.json $f"
  done
} > scripts/manifest_classify.txt
n=$(wc -l < scripts/manifest_classify.txt)
OUTDIR=$P/out/classify sbatch --parsable --export=ALL --array=0-$((n - 1)) scripts/classify_task.sbatch t4-gate scripts/manifest_classify.txt
