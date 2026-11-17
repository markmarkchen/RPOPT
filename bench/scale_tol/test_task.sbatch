#!/bin/bash
#SBATCH --job-name=st_test
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=01:00:00
#SBATCH --output=/scratch/negishi/hsuhsing/scaletol/logs/%x_%A_%a.out
# usage: sbatch --array=0-N test_task.sbatch <bins> <manifest "binary test-name"> <outdir>
# One test per task: <bins>/tests/<binary> --exact <name> --test-threads=1, run from the source tree (tests read bench/problems).
set -euo pipefail
W=/scratch/negishi/hsuhsing/scaletol
bins=$W/bins/$1
out=$3
mkdir -p "$out"
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" "$2")
set -- $line
b=$1; t=$2
cd "$W/src/v1"
if "$bins/tests/$b" --exact "$t" --test-threads=1 > "$out/$b.${t//::/_}.log" 2>&1; then echo "PASS $b $t" > "$out/$b.${t//::/_}.res"; else echo "FAIL $b $t" > "$out/$b.${t//::/_}.res"; fi
