#!/bin/bash
#SBATCH --job-name=r1c_test
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=00:40:00
#SBATCH --output=/home/hsuhsing/rpopt/rank1cost/logs/%x_%A_%a.out
# usage: sbatch --array=0-N test_task.sbatch <manifest> <mask>   lines: "<test binary> <test name>"; runs one test with MPLCP_R1COST=<mask>
set -euo pipefail
R=$HOME/rpopt/rank1cost
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" "$1") "$2"
b=$1; t=$2; mask=$3
cd "$R/src/new/ppopt_rs"
echo "test $b $t mask $mask"
MPLCP_R1COST=$mask "$R/bins/new-gate/$b" --exact "$t" --test-threads=1
