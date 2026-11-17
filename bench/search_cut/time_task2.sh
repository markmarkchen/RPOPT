#!/bin/bash
#SBATCH --job-name=sc_time2
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --exclude=a420
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=00:10:00
#SBATCH --output=/scratch/negishi/hsuhsing/search-cut/logs/%x_%A_%a.out
#SBATCH --error=/scratch/negishi/hsuhsing/search-cut/logs/%x_%A_%a.err
# usage: sbatch --array=0-N time_task2.sh <manifest>   lines "<name> <path> <alt> <reps>"
# Release builds of examples/sc_time (in-process median over <reps> timed solves after one warm-up solve, in ms): sc = search-cut (tag fin), main = d62077a,
# main2 = a second copy of main (A/A). One process per binary, shuffled order, same node. Writes "node .. load .." and one "<binary> <median_ms> <min_ms>" line each.
set -euo pipefail
W=/scratch/negishi/hsuhsing/search-cut
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $W/$1)
name=$1; path=$2; alt=$3; reps=$4
out=$W/out_time2; mkdir -p $out
res=$out/$name.$alt.time
[ -s $res ] && exit 0
{
  echo "node $(hostname -s) load $(cut -d' ' -f1-3 /proc/loadavg)"
  for b in $(printf "%s\n" sc main main2 | shuf); do
    case $b in sc) bin=$W/bin/fin/release/sc_time;; main) bin=$W/bin/main/release/sc_time;; main2) bin=$W/bin/main/release/sc_time_2;; esac
    echo "$b $(RAYON_NUM_THREADS=1 $bin $path $reps | cut -d' ' -f3,4)"
  done
} > $res.tmp
mv $res.tmp $res
