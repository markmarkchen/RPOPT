#!/bin/bash
#SBATCH --job-name=rf_time
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=02:00:00
#SBATCH --output=/home/hsuhsing/rpopt/rejectfix/logs/%x_%A_%a.out
# usage: sbatch --array=0-N time_task.sbatch <new-bins> <old-bins> <manifest "name path alt mode"> <outdir>
# mode ALL: new, old, old (A/A) once each; AB: new and old; AA: old and old. Order shuffled on one node; writes solve_s per binary, the node and its load.
set -euo pipefail
new=$HOME/rpopt/rejectfix/bins/$1/region_hash
old=$HOME/rpopt/rejectfix/bins/$2/region_hash
out=$4
mkdir -p "$out"
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" "$3")
set -- $line
name=$1; path=$2; alt=$3; mode=$4
res="$out/$name.$alt.$mode.time"
[ -s "$res" ] && exit 0
case $mode in ALL) runs="new old old2" ;; AB) runs="new old" ;; AA) runs="old old2" ;; esac
{
  echo "node $(hostname -s) load $(cut -d' ' -f1-3 /proc/loadavg)"
  for b in $(for x in $runs; do echo $x; done | shuf); do
    case $b in new) bin=$new ;; *) bin=$old ;; esac
    s=$("$bin" mplcp "$path" | grep -o 'solve_s [0-9.]*' | cut -d' ' -f2)
    echo "$b $s"
  done
} > "$res.tmp"
mv "$res.tmp" "$res"
