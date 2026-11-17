#!/bin/bash
#SBATCH --job-name=sc_cg
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --exclude=a420
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=00:10:00
#SBATCH --output=/scratch/negishi/hsuhsing/search-cut/logs/%x_%A_%a.out
#SBATCH --error=/scratch/negishi/hsuhsing/search-cut/logs/%x_%A_%a.err
# usage: sbatch --array=0-N cg_task.sh <manifest>   lines "<label> <bin tag> <name> <path> [MPLCP_SEARCH_CUT mask]"
# callgrind of the profiling-profile flame_solve (mplcp) on one problem: exclusive, inclusive and call-count annotations.
set -euo pipefail
W=/scratch/negishi/hsuhsing/search-cut
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $W/$1)
label=$1; tag=$2; name=$3; path=$4; mask=${5:-}
out=$W/out_cg; mkdir -p $out
[ -s $out/$label.$name.call ] && exit 0
if [ -n "$mask" ]; then export MPLCP_SEARCH_CUT=$mask; fi
RAYON_NUM_THREADS=1 valgrind --tool=callgrind --callgrind-out-file=$out/$label.$name.cg $W/bin/$tag/prof/flame_solve mplcp $path > $out/$label.$name.out 2> $out/$label.$name.vg
callgrind_annotate --auto=no --threshold=100 $out/$label.$name.cg > $out/$label.$name.excl
callgrind_annotate --auto=no --inclusive=yes --threshold=100 $out/$label.$name.cg > $out/$label.$name.incl
callgrind_annotate --auto=no --tree=calling --threshold=100 $out/$label.$name.cg > $out/$label.$name.call.tmp
mv $out/$label.$name.call.tmp $out/$label.$name.call
