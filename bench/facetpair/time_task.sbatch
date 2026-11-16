#!/bin/bash
#SBATCH --job-name=fp_time
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=04:00:00
#SBATCH --output=/scratch/negishi/hsuhsing/facetpair/logs/%x_%A_%a.out
# usage: sbatch --array=0-N time_task.sbatch <new-bins> <old-bins> <manifest "name path alt mode [ENV=val ...]"> <outdir>
# mode AB: new (run with the ENV of the line) and old; AA: old and old. Order shuffled on one node; writes solve_s per run, the node and its load.
set -euo pipefail
new=$HOME/rpopt/facetpair/bins/$1/region_hash
old=$HOME/rpopt/facetpair/bins/$2/region_hash
out=$4
mkdir -p "$out"
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" "$3")
set -- $line
name=$1; path=$2; alt=$3; mode=$4; shift 4
res="$out/$name.$alt.$mode.time"
[ -s "$res" ] && exit 0
case $mode in AB) runs="new old" ;; AA) runs="old old2" ;; esac
{
  echo "node $(hostname -s) load $(cut -d' ' -f1-3 /proc/loadavg)"
  for b in $(for x in $runs; do echo $x; done | shuf); do
    case $b in new) bin=$new; e="$*" ;; *) bin=$old; e="" ;; esac
    s=$(env $e "$bin" mplcp "$path" | grep -o 'solve_s [0-9.]*' | cut -d' ' -f2)
    echo "$b $s"
  done
} > "$res.tmp"
mv "$res.tmp" "$res"
