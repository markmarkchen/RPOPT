#!/bin/bash
#SBATCH --job-name=cd_gate
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=01:00:00
#SBATCH --exclude=a420
#SBATCH --output=/scratch/negishi/hsuhsing/chebdual/logs/%x_%A_%a.out
# usage: sbatch --array=0-N gate_task.sbatch <bins-dir> <manifest "name path"> <outdir> [ENV=val ...]
# writes <outdir>/<name>.sets and .out (region_hash line and counters); skips finished problems
set -euo pipefail
bin=$HOME/rpopt/chebdual/bins/$1/region_hash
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
env RPOPT_SETS_OUT="$out/$name.sets" "$@" "$bin" mplcp "$path" > "$out/$name.out.tmp" 2> "$out/$name.err"
mv "$out/$name.out.tmp" "$out/$name.out"
