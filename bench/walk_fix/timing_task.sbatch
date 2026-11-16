#!/bin/bash
#SBATCH --job-name=wf_timing
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=02:00:00
#SBATCH --output=/home/hsuhsing/rpopt/walk-fix/logs/%x_%A_%a.out
# usage: sbatch --array=0-N timing_task.sbatch <new-bins> <old-bins> <manifest> <outdir>
# manifest lines: "<name> <path> <alternation>"; one task = one (problem, alternation): the new binary, the old one and the old one again
# (A/A), each solved once, in shuffled order on the same node. Writes <outdir>/<name>.<alt>.time with solve_s per binary, the node and its load.
set -euo pipefail
new=$HOME/rpopt/walk-fix/bins/$1
old=$HOME/rpopt/walk-fix/bins/$2
out=$4
mkdir -p "$out"
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" "$3")
set -- $line
name=$1
path=$2
alt=$3
res="$out/$name.$alt.time"
[ -s "$res" ] && exit 0
{
  echo "node $(hostname -s) load $(cut -d' ' -f1-3 /proc/loadavg)"
  for b in $(printf 'new\nold\nold2\n' | shuf); do
    case $b in new) bin=$new ;; *) bin=$old ;; esac
    s=$("$bin/region_hash" mplcp "$path" | grep -o 'solve_s [0-9.]*' | cut -d' ' -f2)
    echo "$b $s"
  done
} > "$res.tmp"
mv "$res.tmp" "$res"
