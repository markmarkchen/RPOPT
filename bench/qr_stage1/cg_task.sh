#!/bin/bash
#SBATCH --job-name=q1_cg
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=01:00:00
#SBATCH --output=/scratch/negishi/hsuhsing/qr-stage1/logs/%x_%A_%a.out
#SBATCH --error=/scratch/negishi/hsuhsing/qr-stage1/logs/%x_%A_%a.err
# usage: sbatch --array=0-N cg_task.sh   manifest cg_manifest.txt lines "<tag> <name> <path>"
# callgrind instruction counts (deterministic) of the release region_hash of <tag> on one problem
set -euo pipefail
W=/scratch/negishi/hsuhsing/qr-stage1
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $W/cg_manifest.txt)
tag=$1; name=$2; path=$3
out=$W/out_cg; mkdir -p $out
[ -s $out/$tag.$name.ann ] && exit 0
RAYON_NUM_THREADS=1 valgrind --tool=callgrind --callgrind-out-file=$out/$tag.$name.cg $W/bin/$tag/release/region_hash mplcp $path > $out/$tag.$name.out 2> $out/$tag.$name.vg
callgrind_annotate $out/$tag.$name.cg > $out/$tag.$name.ann.tmp
mv $out/$tag.$name.ann.tmp $out/$tag.$name.ann
