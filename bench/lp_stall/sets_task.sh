#!/bin/bash
#SBATCH --job-name=ls_sets
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=00:10:00
#SBATCH --exclude=a420
#SBATCH --output=/scratch/negishi/hsuhsing/lp-stall/logs/%x_%A_%a.out
#SBATCH --error=/scratch/negishi/hsuhsing/lp-stall/logs/%x_%A_%a.err
# usage: sbatch --array=0-N sets_task.sh <manifest>   lines "<tag main|new> <alg> <name> <path>"
# gate-profile region_hash (default row rounding: the hash includes float values) plus the sorted active sets; one solve per task, serial.
set -euo pipefail
W=/scratch/negishi/hsuhsing/lp-stall
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $W/$1)
tag=$1; alg=$2; name=$3; path=$4
out=$W/out_sets/$tag/$alg; mkdir -p $out
[ -s $out/$name.out ] && exit 0
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)"
RAYON_NUM_THREADS=1 RPOPT_SETS_OUT=$out/$name.sets $W/bin/$tag/gate/region_hash $alg $path > $out/$name.out.tmp
mv $out/$name.out.tmp $out/$name.out
