#!/bin/bash
#SBATCH --job-name=fp_gate
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=04:00:00
#SBATCH --output=/scratch/negishi/hsuhsing/facetpair/logs/%x_%A_%a.out
# usage: sbatch --array=0-N gate_task.sbatch <bins> <manifest "name path"> <outdir> [ENV=val ...]
# writes <outdir>/<name>.sets and .out (region_hash lines and counters); skips finished problems
set -euo pipefail
bin=$HOME/rpopt/facetpair/bins/$1/region_hash
man=$2
out=$3
shift 3
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" "$man")
set -- $line "$@"
name=$1
path=$2
shift 2
mkdir -p "$out"
[ -s "$out/$name.out" ] && exit 0
env RPOPT_SETS_OUT="$out/$name.sets" "$@" "$bin" mplcp "$path" > "$out/$name.out.tmp"
mv "$out/$name.out.tmp" "$out/$name.out"
