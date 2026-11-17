#!/bin/bash
#SBATCH --job-name=st_hash
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=04:00:00
#SBATCH --output=/scratch/negishi/hsuhsing/scaletol/logs/%x_%A_%a.out
# usage: sbatch --array=0-N hash_task.sbatch <bins> <algorithm> <manifest "name path"> <outdir> [ENV=val ...]
# writes <outdir>/<name>.sets and .out (region_hash lines); skips finished problems
set -euo pipefail
W=/scratch/negishi/hsuhsing/scaletol
bin=$W/bins/$1/region_hash
alg=$2; man=$3; out=$4
shift 4
ENVS=("$@")
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" "$man")
set -- $line
name=$1; path=$2
mkdir -p "$out"
[ -s "$out/$name.out" ] && exit 0
env RPOPT_SETS_OUT="$out/$name.sets" "${ENVS[@]}" "$bin" "$alg" "$path" > "$out/$name.out.tmp"
mv "$out/$name.out.tmp" "$out/$name.out"
