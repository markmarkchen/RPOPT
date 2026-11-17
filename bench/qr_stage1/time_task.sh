#!/bin/bash
#SBATCH --job-name=q1_time
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=02:30:00
#SBATCH --output=/scratch/negishi/hsuhsing/qr-stage1/logs/%x_%A_%a.out
#SBATCH --error=/scratch/negishi/hsuhsing/qr-stage1/logs/%x_%A_%a.err
# usage: sbatch [--mem=..] --array=0-N time_task.sh <manifest name> ; lines "<name> <path> <alt> <mode> <reps>"
# mode AB = q1, main (2 solves); AA = main, main2 (2 solves); ABA = q1, main, main2 shuffled; reps = repeats per binary inside the
# task (sub-second problems only). Release builds (fat LTO). Writes the node, its load and one "<binary> <solve_s>" line per solve.
set -euo pipefail
W=/scratch/negishi/hsuhsing/qr-stage1
NEW=${NEW:-q1}
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $W/$1.txt)
name=$1; path=$2; alt=$3; mode=$4; reps=$5
out=$W/out_time_$NEW; mkdir -p $out
res=$out/$name.$alt.$mode.time
[ -s $res ] && exit 0
case $mode in ABA) bs="new main main2";; AB) bs="new main";; AA) bs="main main2";; esac
{
  echo "node $(hostname -s) load $(cut -d' ' -f1-3 /proc/loadavg)"
  for b in $(printf "%s\n" $bs | shuf); do
    case $b in new) d=$NEW;; *) d=main;; esac
    for r in $(seq 1 $reps); do
      s=$(RAYON_NUM_THREADS=1 $W/bin/$d/release/region_hash mplcp $path | grep -o "solve_s [0-9.]*" | cut -d" " -f2)
      echo "${b/new/q1} $s"
    done
  done
} > $res.tmp
mv $res.tmp $res
