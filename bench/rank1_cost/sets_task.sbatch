#!/bin/bash
#SBATCH --job-name=r1c_sets
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=02:00:00
#SBATCH --output=/home/hsuhsing/rpopt/rank1cost/logs/%x_%A_%a.out
# usage: sbatch --array=0-N sets_task.sbatch <manifest>    lines: "<tag> <mask> <name> <path>"
# region_hash mplcp: sorted active sets and rows rounded to 1e-6; outputs on scratch; skips finished problems
set -euo pipefail
R=$HOME/rpopt/rank1cost
O=/scratch/negishi/hsuhsing/rank1cost/out/sets
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" "$1")
tag=$1; mask=$2; name=$3; path=$4
out=$O/$tag-$mask
mkdir -p "$out"
[ -s "$out/$name.out" ] && exit 0
MPLCP_R1COST=$mask RPOPT_HASH_SCALE=1e6 RPOPT_SETS_OUT="$out/$name.sets" "$R/bins/$tag-gate/region_hash" mplcp "$path" > "$out/$name.out.tmp"
mv "$out/$name.out.tmp" "$out/$name.out"
