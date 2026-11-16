#!/bin/bash
#SBATCH --job-name=wf_attr
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=02:00:00
#SBATCH --output=/home/hsuhsing/rpopt/walk-fix/logs/%x_%A_%a.out
# usage: sbatch --array=0-N attr_task.sbatch <bins-dir-name> <manifest> <outdir>
# manifest lines: "<tool> <problem> <variant> <mask>"; tool is walk_scale (variant as in walk_scale) or region_hash (variant ignored).
# Runs with RPOPT_FIX_OFF=<mask> (bits of the walk fixes switched off) and writes <outdir>/<problem>.<variant>.m<mask>.{sets,res}
set -euo pipefail
bins=$HOME/rpopt/walk-fix/bins/$1
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" "$2")
out=$3
mkdir -p "$out"
set -- $line
tool=$1
prob=$2
var=$3
mask=$4
tag=$(echo "$var" | tr ':' '_')
base="$out/$prob.$tag.m$mask"
[ -s "$base.res" ] && exit 0
export RPOPT_FIX_OFF=$mask
if [ "$tool" = walk_scale ]; then
  "$bins/walk_scale" "$HOME/rpopt/walk-fix/probs/$prob.json" "$var" "$base.sets" > "$base.res.tmp"
else
  RPOPT_SETS_OUT="$base.sets" "$bins/region_hash" mplcp "$HOME/rpopt/walk-fix/probs/$prob.json" > "$base.res.tmp"
fi
mv "$base.res.tmp" "$base.res"
