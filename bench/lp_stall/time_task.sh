#!/bin/bash
#SBATCH --job-name=ls_time
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=00:10:00
#SBATCH --exclude=a420
#SBATCH --output=/scratch/negishi/hsuhsing/lp-stall/logs/%x_%A_%a.out
#SBATCH --error=/scratch/negishi/hsuhsing/lp-stall/logs/%x_%A_%a.err
# usage: sbatch --array=0-N time_task.sh <manifest>   lines "<name> <alg> <path> <alt> <mode> <reps>"
# Release builds (fat LTO), serial. Binaries: new, main, main2 (a second copy of main's binary for the A/A pair).
# mode ABA = new, main, main2 once each per task (problems under 5 s); AB = new, main; AA = main, main2 (problems over 5 s, one pair per task).
# reps = solves per binary inside the task (2 for the long ones, 5 for sub-second ones). Binaries run in shuffled order; the task writes the node, its load
# and one "<binary> <solve_s>" line per solve.
set -euo pipefail
W=/scratch/negishi/hsuhsing/lp-stall
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $W/$1)
name=$1; alg=$2; path=$3; alt=$4; mode=$5; reps=$6
out=$W/${TIME_OUT:-out_time}; mkdir -p $out
res=$out/$name.$alt.$mode.time
[ -s $res ] && exit 0
case $mode in ABA) bs="new main main2";; AB) bs="new main";; AA) bs="main main2";; esac
{
  echo "node $(hostname -s) load $(cut -d' ' -f1-3 /proc/loadavg)"
  for b in $(printf "%s\n" $bs | shuf); do
    case $b in new) exe=$W/bin/new/release/region_hash;; main) exe=$W/bin/main/release/region_hash;; main2) exe=$W/bin/main/release/region_hash2;; esac
    for r in $(seq 1 $reps); do
      s=$(RPOPT_LPSTALL=${NEW_K:-1000} RAYON_NUM_THREADS=1 $exe $alg $path | grep -o "solve_s [0-9.]*" | cut -d" " -f2)
      echo "$b $s"
    done
  done
} > $res.tmp
mv $res.tmp $res
