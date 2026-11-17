#!/bin/bash
#SBATCH --job-name=st_time
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=02:00:00
#SBATCH --output=/scratch/negishi/hsuhsing/scaletol/logs/%x_%A_%a.out
# usage: sbatch --array=0-N time_task.sbatch <release-bins> <manifest "name path alt mode reps"> <outdir>
# One task = one (problem, alternation, comparison pair). The same binary runs with TOL_SCALE=1 and TOL_SCALE=0 (mode AB), or TOL_SCALE=0 twice (mode AA),
# `reps` solves each, order shuffled, on one node. Writes solve_s per run, the node and its load.
set -euo pipefail
W=/scratch/negishi/hsuhsing/scaletol
bin=$W/bins/$1/region_hash
out=$3
mkdir -p "$out"
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" "$2")
set -- $line
name=$1; path=$2; alt=$3; mode=$4; reps=$5
res="$out/$name.$alt.$mode.time"
[ -s "$res" ] && exit 0
case $mode in AB) runs="1 0" ;; AA) runs="0 0b" ;; esac
{
  echo "node $(hostname -s) load $(cut -d' ' -f1-3 /proc/loadavg)"
  for r in $(for x in $runs; do for i in $(seq $reps); do echo "$x"; done; done | shuf); do
    t=${r%b}
    s=$(TOL_SCALE=$t "$bin" mplcp "$path" | grep -o 'solve_s [0-9.]*' | cut -d' ' -f2)
    echo "$r $s"
  done
} > "$res.tmp"
mv "$res.tmp" "$res"
