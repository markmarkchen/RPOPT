#!/bin/bash
#SBATCH --job-name=r1c_count
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=01:00:00
#SBATCH --output=/home/hsuhsing/rpopt/rank1cost/logs/%x_%A_%a.out
# usage: sbatch --array=0-N count_task.sbatch <manifest> <mask>   lines: "<name> <path>"
# one cold solve with the radius_split counters (gap_ledger): r1 slots 13 to 16 (early check, early skip, two-row test, two-row hits) and the class tables
set -euo pipefail
R=$HOME/rpopt/rank1cost
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" "$1") "$2"
name=$1; path=$2; mask=$3
out=$R/out/count-$mask
mkdir -p "$out"
[ -s "$out/$name.json" ] && exit 0
MPLCP_R1COST=$mask RAYON_NUM_THREADS=1 "$R/bins/new-release/gap_ledger" mplcp "$path" > "$out/$name.json.tmp"
mv "$out/$name.json.tmp" "$out/$name.json"
