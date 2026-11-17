#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:12:00 --exclude=a420 -J bc_task -o /home/hsuhsing/rpopt/bcensus/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/bcensus/logs/%x_%A_%a.err
# usage: sbatch --array=0-13 task.sbatch <manifest>   (line = "<problem> <shadow_every>")
# One task = one problem: a plain alg_time reference (main's binary, same code with the feature off), then build_census (run 1 records, run 2 shadow).
set -euo pipefail
H=~/rpopt/bcensus
export RAYON_NUM_THREADS=1
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
set -- $line
P=$H/probs/$1.json; EVERY=$2
OUT=$H/out/$1
[ -s $OUT/$1.json ] && exit 0
mkdir -p $OUT
echo "node $(hostname -s) load0 $(cut -d' ' -f1 /proc/loadavg)" > $OUT/$1.node.txt
AT=~/rpopt/degprof/bin/alg_time
ms=$($AT mplcp 3 $P | awk '{print $4}')
reps=$(awk -v t=$ms 'BEGIN{print (t<0.4)?301:(t<4)?101:(t<40)?31:(t<150)?11:5}')
echo "plain $($AT mplcp $reps $P)" >> $OUT/$1.node.txt
timeout 9m $H/bin/build_census $P $OUT $EVERY > $OUT/$1.log 2> $OUT/$1.err
echo "load1 $(cut -d' ' -f1 /proc/loadavg)" >> $OUT/$1.node.txt
