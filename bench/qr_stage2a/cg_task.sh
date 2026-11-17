#!/bin/bash
#SBATCH --job-name=q2_cg
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=01:30:00
#SBATCH --output=/scratch/negishi/hsuhsing/qr-stage2a/logs/%x_%A_%a.out
#SBATCH --error=/scratch/negishi/hsuhsing/qr-stage2a/logs/%x_%A_%a.err
# usage: sbatch --array=0-N cg_task.sh <manifest>   lines "<label> <bin tag> <qr 0|1> <name> <path>"
# callgrind instruction counts (deterministic) of the release region_hash of <bin tag> on one problem
set -euo pipefail
W=/scratch/negishi/hsuhsing/qr-stage2a
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $W/$1)
label=$1; tag=$2; qr=$3; name=$4; path=$5
out=$W/out_cg; mkdir -p $out
[ -s $out/$label.$name.ann ] && exit 0
MPLCP_QR=$qr RAYON_NUM_THREADS=1 valgrind --tool=callgrind --callgrind-out-file=$out/$label.$name.cg $W/bin/$tag/release/region_hash mplcp $path > $out/$label.$name.out 2> $out/$label.$name.vg
callgrind_annotate $out/$label.$name.cg > $out/$label.$name.ann.tmp
mv $out/$label.$name.ann.tmp $out/$label.$name.ann
