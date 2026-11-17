#!/bin/bash
#SBATCH --job-name=sc_test
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --exclude=a420
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=00:10:00
#SBATCH --output=/scratch/negishi/hsuhsing/search-cut/logs/%x_%A_%a.out
#SBATCH --error=/scratch/negishi/hsuhsing/search-cut/logs/%x_%A_%a.err
# usage: sbatch --array=0-N test_task.sh <manifest>   lines "<tag> <binary> [filter]"; gate-profile test binaries of src-<tag>
set -euo pipefail
W=/scratch/negishi/hsuhsing/search-cut
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $W/$1)
TAG=$1; exe=$2; shift 2
out=$W/out_test/$TAG; mkdir -p $out
cd $W/src-$TAG
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)"
RAYON_NUM_THREADS=1 $W/bin/$TAG/tests/$exe --test-threads=1 "$@" > $out/$exe.${1:-all}.log 2>&1 && echo "PASS $exe $*" > $out/$exe.${1:-all}.res || { echo "FAIL $exe $*" > $out/$exe.${1:-all}.res; exit 1; }
