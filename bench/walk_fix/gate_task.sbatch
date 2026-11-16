#!/bin/bash
#SBATCH --job-name=wf_gate
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=02:00:00
#SBATCH --output=/home/hsuhsing/rpopt/walk-fix/logs/%x_%A_%a.out
# usage: sbatch --array=0-N gate_task.sbatch <bins-dir-name> <manifest> <outdir>   manifest lines: "<name> <path>"
# writes <outdir>/<name>.sets (sorted active sets, RPOPT_SETS_OUT) and <name>.out (region_hash line); skips finished problems
set -euo pipefail
bins=$HOME/rpopt/walk-fix/bins/$1
man=$2
out=$3
mkdir -p "$out"
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" "$man")
set -- $line
name=$1
path=$2
[ -s "$out/$name.out" ] && exit 0
RPOPT_SETS_OUT="$out/$name.sets" "$bins/region_hash" mplcp "$path" > "$out/$name.out.tmp"
mv "$out/$name.out.tmp" "$out/$name.out"
