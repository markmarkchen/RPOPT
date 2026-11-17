#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J bc2_check -o /home/hsuhsing/rpopt/build-census-2/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/build-census-2/logs/%x_%A_%a.err
# usage: sbatch --array=0-3 check_task.sbatch <manifest>   (line = problem name). One task = one problem: one mplcp solve, then the QP check of its infeasible-exit suspects.
set -euo pipefail
H=~/rpopt/build-census-2
export RAYON_NUM_THREADS=1
P=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
[ -s $H/out/$P.check.json ] && exit 0
mkdir -p $H/out
echo "node $(hostname -s) load0 $(cut -d' ' -f1 /proc/loadavg)" > $H/out/$P.check.node.txt
timeout 9m $H/bin/infeasible_exit_check $H/probs/$P.json $H/census/$P.json $H/out/$P.check.json > $H/out/$P.check.log 2> $H/out/$P.check.err
echo "load1 $(cut -d' ' -f1 /proc/loadavg)" >> $H/out/$P.check.node.txt
