#!/bin/bash
#SBATCH --job-name=cd_ws
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=01:00:00
#SBATCH --exclude=a420
#SBATCH --output=/scratch/negishi/hsuhsing/chebdual/logs/%x_%A_%a.out
# usage: sbatch --array=0-N ws_task.sbatch <bins-dir> <manifest "problem-file variant"> <outdir> [ENV=val ...]
# the 50 walk variants (examples/walk_scale); writes <outdir>/<problem>.<variant>.res / .sets / .rj
set -euo pipefail
bin=$HOME/rpopt/chebdual/bins/$1/walk_scale
man=$2
out=$3
shift 3
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" "$man")
set -- $line "$@"
prob=$1; var=$2; shift 2
tag=$(echo "$var" | tr ': =/' '____')
name=$(basename "$prob" .json)
mkdir -p "$out"
res="$out/$name.$tag"
[ -s "$res.res" ] && exit 0
env "$@" "$bin" "$HOME/rpopt/walk-fix/probs/$prob" "$var" "$res.sets" > "$res.res.tmp" 2> "$res.rj"
mv "$res.res.tmp" "$res.res"
