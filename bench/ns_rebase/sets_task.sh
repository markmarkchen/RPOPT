#!/bin/bash
#SBATCH --job-name=nr_sets
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=02:30:00
#SBATCH --output=/scratch/negishi/hsuhsing/ns-rebase/logs/%x_%A_%a.out
#SBATCH --error=/scratch/negishi/hsuhsing/ns-rebase/logs/%x_%A_%a.err
# usage: sbatch --array=0-313 sets_task.sh   manifest sets_manifest.txt lines "<tag main|nr> <name> <path>"
# gate-profile region_hash at the default row rounding (1e-9: the hash includes float values) plus the sorted active sets.
set -euo pipefail
W=/scratch/negishi/hsuhsing/ns-rebase
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $W/sets_manifest.txt)
tag=$1; name=$2; path=$3
out=$W/out_sets/$tag; mkdir -p $out
[ -s $out/$name.out ] && exit 0
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)"
RAYON_NUM_THREADS=1 RPOPT_SETS_OUT=$out/$name.sets $W/bin/$tag/gate/region_hash mplcp $path > $out/$name.out.tmp
mv $out/$name.out.tmp $out/$name.out
