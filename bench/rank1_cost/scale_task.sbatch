#!/bin/bash
#SBATCH --job-name=r1c_scale
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=01:00:00
#SBATCH --output=/home/hsuhsing/rpopt/rank1cost/logs/%x_%A_%a.out
# usage: sbatch --array=0-N scale_task.sbatch <manifest>    lines: "<tag> <mask> <problem-file> <variant>" (walk_scale: sorted sets of a scaled program)
set -euo pipefail
R=$HOME/rpopt/rank1cost
O=/scratch/negishi/hsuhsing/rank1cost/out/scale
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" "$1")
tag=$1; mask=$2; prob=$3; var=$4
name=$(basename "$prob" .json)
vt=$(echo "$var" | tr ':' '_')
out=$O/$tag-$mask
mkdir -p "$out"
[ -s "$out/$name.$vt.res" ] && exit 0
MPLCP_R1COST=$mask "$R/bins/$tag-gate/walk_scale" "$HOME/rpopt/walk-fix/probs/$prob" "$var" "$out/$name.$vt.sets" > "$out/$name.$vt.res.tmp"
mv "$out/$name.$vt.res.tmp" "$out/$name.$vt.res"
