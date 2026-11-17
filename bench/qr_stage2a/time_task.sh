#!/bin/bash
#SBATCH --job-name=q2_time
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=02:30:00
#SBATCH --output=/scratch/negishi/hsuhsing/qr-stage2a/logs/%x_%A_%a.out
#SBATCH --error=/scratch/negishi/hsuhsing/qr-stage2a/logs/%x_%A_%a.err
# usage: sbatch [--cpus-per-task=.. --mem=..] --array=0-N time_task.sh <manifest>   lines "<name> <path> <alt> <mode> <reps>"
# Release builds (fat LTO), serial. Binaries: on = q2 with MPLCP_QR=1, off = q2 with the switch off, main, main2 (a second copy of main for the A/A pair).
# mode AB = on, main; OB = off, main; AA = main, main2; ALL = on, off, main, main2 (short problems). reps = repeats per binary inside the task
# (sub-second problems only). Each task runs its binaries in shuffled order and writes the node, its load and one "<binary> <solve_s>" line per solve.
set -euo pipefail
W=/scratch/negishi/hsuhsing/qr-stage2a
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $W/$1)
name=$1; path=$2; alt=$3; mode=$4; reps=$5
out=$W/out_time; mkdir -p $out
res=$out/$name.$alt.$mode.time
[ -s $res ] && exit 0
case $mode in AB) bs="on main";; OB) bs="off main";; AA) bs="main main2";; ALL) bs="on off main main2";; esac
{
  echo "node $(hostname -s) load $(cut -d' ' -f1-3 /proc/loadavg)"
  for b in $(printf "%s\n" $bs | shuf); do
    case $b in on) d=q2; qr=1;; off) d=q2; qr=0;; *) d=main; qr=0;; esac
    for r in $(seq 1 $reps); do
      s=$(MPLCP_QR=$qr RAYON_NUM_THREADS=1 $W/bin/$d/release/region_hash mplcp $path | grep -o "solve_s [0-9.]*" | cut -d" " -f2)
      echo "$b $s"
    done
  done
} > $res.tmp
mv $res.tmp $res
