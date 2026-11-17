#!/bin/bash
#SBATCH --job-name=tpf_ws
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=01:00:00
#SBATCH --output=/scratch/negishi/hsuhsing/tolparams/logs/%x_%A_%a.out
# usage: sbatch --array=0-99 ws_task.sbatch <manifest>   lines "<tag main|tol> <problem file> <variant>" (problems in ~/rpopt/walk-fix/probs)
set -euo pipefail
W=/scratch/negishi/hsuhsing/tolparams
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
tag=$1; prob=$2; var=$3
vt=$(echo "$var" | tr ': =/' '____')
name=$(basename "$prob" .json)
out=$W/out/ws/$tag; mkdir -p $out
res=$out/$name.$vt
[ -s $res.res ] && exit 0
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)"
RAYON_NUM_THREADS=1 $W/bin/$tag/gate/walk_scale $HOME/rpopt/walk-fix/probs/$prob $var $res.sets > $res.res.tmp 2> $res.err
mv $res.res.tmp $res.res
