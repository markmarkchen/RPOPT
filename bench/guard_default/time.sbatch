#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J gd_time -o /home/hsuhsing/rpopt/guard-default/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/guard-default/logs/%x_%A_%a.err
# usage: sbatch --array=0-N time.sbatch <manifest>   manifest line: "<ab|aa> <problem> <alternation>"
# ab: mplcp (new default) against combinatorial, one solve each in shuffled order; aa: mplcp against a second run of the same binary (noise floor).
# Release region_hash prints the solve time (solve_s) of its one solve; the ratio is formed afterwards from the task's file.
set -euo pipefail
H=~/rpopt/guard-default
read -r kind name alt < <(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $H/src/bench/guard_default/$1)
f=$H/out/time/$kind.$name.$alt.txt; mkdir -p $H/out/time
[ -s $f ] && exit 0
export RAYON_NUM_THREADS=1
case $kind in ab) vars="A:mplcp B:combinatorial";; aa) vars="A:mplcp A2:mplcp";; esac
vars=$(for v in $vars; do echo "$RANDOM $v"; done | sort -n | cut -d' ' -f2)
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg) problem $name kind $kind alt $alt" > $f.tmp
for v in $vars; do
  echo "${v%%:*} ${v##*:} $($H/bin/region_hash_rel ${v##*:} $H/src/bench/problems_large/$name.json | grep -o 'solve_s [0-9.]*')" >> $f.tmp
done
mv $f.tmp $f
