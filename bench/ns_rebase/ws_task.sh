#!/bin/bash
#SBATCH --job-name=nr_ws
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=01:00:00
#SBATCH --output=/scratch/negishi/hsuhsing/ns-rebase/logs/%x_%A_%a.out
#SBATCH --error=/scratch/negishi/hsuhsing/ns-rebase/logs/%x_%A_%a.err
# usage: sbatch --array=0-99 ws_task.sh   manifest ws_manifest.txt lines "<tag main|nr> <problem file> <variant>"
# walk_scale (gate profile): one scaled solve per task; writes <out>/<name>.<variant>.res (RESULT line) and .sets
set -euo pipefail
W=/scratch/negishi/hsuhsing/ns-rebase
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $W/ws_manifest.txt)
tag=$1; prob=$2; var=$3
vt=$(echo "$var" | tr ': =/' '____')
name=$(basename "$prob" .json)
out=$W/out_ws/$tag; mkdir -p $out
res=$out/$name.$vt
[ -s $res.res ] && exit 0
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)"
RAYON_NUM_THREADS=1 $W/bin/$tag/gate/walk_scale $HOME/rpopt/walk-fix/probs/$prob $var $res.sets > $res.res.tmp 2> $res.err
mv $res.res.tmp $res.res
