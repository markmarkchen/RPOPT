#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J mb_time -o /home/hsuhsing/rpopt/masses-build/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/masses-build/logs/%x_%A_%a.err
# usage: sbatch --array=0-N time.sbatch <manifest> [binary tag, default g1]
# manifest line: "<kind> <problem> <reps> <alt> <gfrac>": kind ab = default vs RPOPT_GUARD_FRAC=<gfrac>, aa = default vs default (the A/A pair), abc = default, default copy and <gfrac> in one task.
# Each variant is a separate sc_time process (1 warm-up solve, then <reps> timed solves, median); the order inside a task is shuffled. Ratios are formed inside the task.
set -euo pipefail
H=~/rpopt/masses-build
TAG=${2:-g1}
read -r kind problem reps alt gfrac < <(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $H/src/bench/masses_build/$1)
out=$H/out/time; mkdir -p $out
f=$out/$kind.$problem.$alt.txt
[ -s $f ] && exit 0
case $kind in ab) vars="A B";; aa) vars="A A2";; abc) vars="A A2 B";; esac
vars=$(for v in $vars; do echo "$RANDOM $v"; done | sort -n | cut -d' ' -f2)
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg) problem $problem kind $kind alt $alt reps $reps" > $f.tmp
export RAYON_NUM_THREADS=1
for v in $vars; do
  if [ $v = B ]; then export RPOPT_GUARD_FRAC=$gfrac; else unset RPOPT_GUARD_FRAC; fi
  echo "$v $($H/bin/sc_time_$TAG $H/src/bench/problems_large/$problem.json $reps)" >> $f.tmp
done
mv $f.tmp $f
