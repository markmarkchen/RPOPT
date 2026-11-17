#!/bin/bash
#SBATCH --job-name=q1_test
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=01:00:00
#SBATCH --output=/scratch/negishi/hsuhsing/qr-stage1/logs/%x_%A_%a.out
#SBATCH --error=/scratch/negishi/hsuhsing/qr-stage1/logs/%x_%A_%a.err
# usage: sbatch --array=0-N test_task.sh   manifest test_manifest.txt lines "<binary> [filter]"; gate-profile test binaries of src-q1
set -euo pipefail
W=/scratch/negishi/hsuhsing/qr-stage1
NEW=${NEW:-q1}
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $W/test_manifest.txt)
exe=$1; shift
out=$W/out_test_$NEW; mkdir -p $out
cd $W/src-$NEW
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)"
RAYON_NUM_THREADS=1 $W/bin/$NEW/tests/$exe --test-threads=1 "$@" > $out/$exe.${1:-all}.log 2>&1 && echo "PASS $exe $*" > $out/$exe.${1:-all}.res || { echo "FAIL $exe $*" > $out/$exe.${1:-all}.res; exit 1; }
