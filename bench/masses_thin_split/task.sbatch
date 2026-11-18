#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J masses-thin-split -o /home/hsuhsing/rpopt/masses-thin-split/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/masses-thin-split/logs/%x_%A_%a.err
# usage: sbatch --array=0-23 task.sbatch <manifest>   (line = "<problem> <solver> <reps>")
# One task = one (problem, solver) on one CPU: degen_profile with reps instrumented solves (class slots and the thin/failed build accumulators BT2),
# then one logged solve (DEGPROF_REGLOG: lines B/F/X for mplcp, P/Q/K/G for parametric_daqp, K/G for combinatorial). Binary: $H/bin/degen_profile.
set -euo pipefail
H=~/rpopt/masses-thin-split
export RAYON_NUM_THREADS=1
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
set -- $line
P=$H/probs/$1.json; S=$2; REPS=$3
mkdir -p $H/out/prof $H/out/log
OUT=$H/out/prof/$1.$S.txt
[ -s $OUT ] && exit 0
CPU=$(taskset -cp $$ | sed 's/.*: //' | cut -d, -f1 | cut -d- -f1)
TMP=$OUT.tmp
echo -e "node\t$(hostname -s)\tload0\t$(cut -d' ' -f1 /proc/loadavg)\tcpu\t$CPU" > $TMP
export DEGPROF_REGLOG=$H/out/log/$1.$S.log
r=$(taskset -c $CPU $H/bin/degen_profile $S $REPS $P)
echo -e "deg\t$r" >> $TMP
echo -e "load1\t$(cut -d' ' -f1 /proc/loadavg)" >> $TMP
[ -s $DEGPROF_REGLOG ] || { echo "empty log" >&2; exit 1; }
mv $TMP $OUT
