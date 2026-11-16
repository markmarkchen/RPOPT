#!/bin/bash
#SBATCH --job-name=wf_classify
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=04:00:00
#SBATCH --output=/home/hsuhsing/rpopt/walk-fix/logs/%x_%A_%a.out
# usage: OUTDIR=<dir> sbatch --export=ALL --array=0-N classify_task.sbatch <bins-dir-name> <manifest>   manifest lines: "<problem.json> <sets.txt>"
set -euo pipefail
bins=$HOME/rpopt/walk-fix/bins/$1
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" "$2")
set -- $line
mkdir -p "$OUTDIR"
res="$OUTDIR/$(basename "$2" .txt).pair"
[ -s "$res" ] && exit 0
"$bins/pair_check" "$1" "$2" > "$res.tmp"
mv "$res.tmp" "$res"
