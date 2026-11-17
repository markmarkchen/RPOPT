#!/bin/bash
#SBATCH --job-name=sc_ann
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --exclude=a420
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=00:10:00
#SBATCH --output=/scratch/negishi/hsuhsing/search-cut/logs/%x_%A_%a.out
#SBATCH --error=/scratch/negishi/hsuhsing/search-cut/logs/%x_%A_%a.err
# usage: sbatch --array=0-N ann_task.sh <manifest>   lines "<label> <bin tag> <name> <path>"
# line-level annotation (source) of a callgrind file of cg_task.sh, run from the work directory so that the relative source paths resolve
set -euo pipefail
W=/scratch/negishi/hsuhsing/search-cut
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $W/$1)
label=$1; name=$3
cd $W
out=$W/out_cg
callgrind_annotate --auto=yes --show-percs=no --threshold=100 $out/$label.$name.cg > $out/$label.$name.src.tmp
mv $out/$label.$name.src.tmp $out/$label.$name.src
