#!/bin/bash
#SBATCH --job-name=ls_test
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=00:10:00
#SBATCH --exclude=a420
#SBATCH --output=/scratch/negishi/hsuhsing/lp-stall/logs/%x_%A_%a.out
#SBATCH --error=/scratch/negishi/hsuhsing/lp-stall/logs/%x_%A_%a.err
# usage: sbatch --array=0-N test_task.sh <manifest>   lines "<binary name prefix>"; gate-profile test binaries of src-new, one binary per task
set -euo pipefail
W=/scratch/negishi/hsuhsing/lp-stall
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $W/$1)
exe=$(ls $W/bin/new/tests/ | grep "^$1" | head -1)
out=$W/out_test; mkdir -p $out
cd $W/src-new
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg) binary $exe"
RAYON_NUM_THREADS=1 $W/bin/new/tests/$exe --test-threads=1 > $out/$1.log 2>&1 && echo "PASS $1" > $out/$1.res || { echo "FAIL $1" > $out/$1.res; exit 1; }
tail -3 $out/$1.log
