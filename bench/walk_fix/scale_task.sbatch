#!/bin/bash
#SBATCH --job-name=wf_scale
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=01:00:00
#SBATCH --output=/home/hsuhsing/rpopt/walk-fix/logs/%x_%A_%a.out
# usage: sbatch --array=0-N scale_task.sbatch <bins-dir-name> <manifest> <outdir>   manifest lines: "<problem-file> <variant>"
set -euo pipefail
bins=$HOME/rpopt/walk-fix/bins/$1
man=$2
out=$3
mkdir -p "$out"
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" "$man")
set -- $line
prob=$1
var=$2
name=$(basename "$prob" .json)
tag=$(echo "$var" | tr ':' '_')
res="$out/$name.$tag.res"
[ -s "$res" ] && exit 0
"$bins/walk_scale" "$HOME/rpopt/walk-fix/probs/$prob" "$var" "$out/$name.$tag.sets" > "$res.tmp"
mv "$res.tmp" "$res"
