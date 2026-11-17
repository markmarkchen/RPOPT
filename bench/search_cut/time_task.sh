#!/bin/bash
#SBATCH --job-name=sc_time
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --exclude=a420
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=00:10:00
#SBATCH --output=/scratch/negishi/hsuhsing/search-cut/logs/%x_%A_%a.out
#SBATCH --error=/scratch/negishi/hsuhsing/search-cut/logs/%x_%A_%a.err
# usage: sbatch --array=0-N time_task.sh <manifest>   lines "<name> <path> <alt> <mode> <reps>"
# Release builds (fat LTO), serial, mplcp. Binaries: sc = search-cut (tag fin, all switches on), main = d62077a, main2 = a second copy of main (the A/A partner).
# mode ALL = sc, main, main2 (problems up to 5 s); AB = sc, main (long problems); AA = main, main2 (long problems). reps = repeats per binary inside the task
# (sub-second problems only). Each task runs its binaries in shuffled order and writes the node, its load and one "<binary> <solve_s>" line per solve.
set -euo pipefail
W=/scratch/negishi/hsuhsing/search-cut
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $W/$1)
name=$1; path=$2; alt=$3; mode=$4; reps=$5
out=$W/out_time; mkdir -p $out
res=$out/$name.$alt.$mode.time
[ -s $res ] && exit 0
case $mode in ALL) bs="sc main main2";; AB) bs="sc main";; AA) bs="main main2";; esac
{
  echo "node $(hostname -s) load $(cut -d' ' -f1-3 /proc/loadavg)"
  for b in $(printf "%s\n" $bs | shuf); do
    case $b in sc) d=fin;; *) d=main;; esac
    bin=$W/bin/$d/release/region_hash
    [ $b = main2 ] && bin=$W/bin/main/release/region_hash_2
    for r in $(seq 1 $reps); do
      s=$(RAYON_NUM_THREADS=1 $bin mplcp $path | grep -o "solve_s [0-9.]*" | cut -d" " -f2)
      echo "$b $s"
    done
  done
} > $res.tmp
mv $res.tmp $res
