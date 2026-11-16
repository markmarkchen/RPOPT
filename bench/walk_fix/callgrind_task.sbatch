#!/bin/bash
#SBATCH --job-name=wf_callgrind
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=04:00:00
#SBATCH --output=/home/hsuhsing/rpopt/walk-fix/logs/%x_%A_%a.out
# usage: sbatch --array=0-N callgrind_task.sbatch <manifest> <outdir>
# manifest lines: "<bins-dir-name> <mask> <problem> <tag>": one callgrind run of region_hash (RPOPT_FIX_OFF=<mask>) on probs/<problem>.json;
# writes <outdir>/<tag>.<problem>.callgrind and the annotated function list <outdir>/<tag>.<problem>.txt (self instruction counts)
set -euo pipefail
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" "$1")
out=$2
mkdir -p "$out"
set -- $line
bins=$HOME/rpopt/walk-fix/bins/$1
mask=$2
prob=$3
tag=$4
base="$out/$tag.$prob"
[ -s "$base.txt" ] && exit 0
RPOPT_FIX_OFF=$mask valgrind --tool=callgrind --callgrind-out-file="$base.callgrind" "$bins/region_hash" mplcp "$HOME/rpopt/walk-fix/probs/$prob.json" > "$base.run" 2> "$base.err"
callgrind_annotate "$base.callgrind" > "$base.txt.tmp"
mv "$base.txt.tmp" "$base.txt"
