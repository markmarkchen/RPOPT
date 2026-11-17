#!/bin/bash
#SBATCH --job-name=tpf_test
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=01:00:00
#SBATCH --output=/scratch/negishi/hsuhsing/tolparams/logs/%x_%A_%a.out
# usage: sbatch --array=0-N test_task.sbatch <manifest "binary test-name"> <outdir>: one test per task, run from the tol source tree
set -euo pipefail
W=/scratch/negishi/hsuhsing/tolparams
out=$2; mkdir -p "$out"  # manifest and outdir: absolute paths
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" "$1")
b=$1; t=$2
cd "$W/src/fix"
if "$W/bin/fix/tests/$b" --exact "$t" --test-threads=1 > "$out/$b.${t//::/_}.log" 2>&1; then echo "PASS $b $t" > "$out/$b.${t//::/_}.res"; else echo "FAIL $b $t" > "$out/$b.${t//::/_}.res"; fi
