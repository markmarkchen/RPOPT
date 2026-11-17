#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J td_task -o /home/hsuhsing/rpopt/thin-diag/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/thin-diag/logs/%x_%A_%a.err
# usage: sbatch --array=0-8 task.sbatch <manifest>   (line = "<problem> <alt> <reps>")
# One task = one (problem, alternation). Runs, in shuffled order on the same node and pinned to the task's CPU: plain alg_time mplcp twice (the A/A pair),
# plain parametric_daqp, then degen_profile for mplcp and parametric_daqp. Every alternation also writes the per-region logs (one extra solve per solver).
# Output out/prof/<problem>.<alt>.txt (tab-separated tag, text or json), logs out/log/<problem>.<alt>.<tag>.log.
set -euo pipefail
H=~/rpopt/thin-diag
export RAYON_NUM_THREADS=1
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
set -- $line
P=$H/probs/$1.json; ALT=$2; REPS=$3
mkdir -p $H/out/prof $H/out/log
OUT=$H/out/prof/$1.$ALT.txt
[ -s $OUT ] && exit 0
CPU=$(taskset -cp $$ | sed 's/.*: //' | cut -d, -f1 | cut -d- -f1)
T="taskset -c $CPU"
TMP=$OUT.tmp; : > $TMP
echo -e "node\t$(hostname -s)\tload0\t$(cut -d' ' -f1 /proc/loadavg)\tcpu\t$CPU" >> $TMP
echo -e "reps\t$REPS" >> $TMP
order=$(printf "plainM\nplainP\nplainM2\ndegM\ndegP\n" | shuf --random-source=<(yes "$1$ALT"))
for t in $order; do
  case $t in
    plainM)  r=$($T $H/bin/alg_time mplcp $REPS $P) ;;
    plainM2) r=$($T $H/bin/alg_time mplcp $REPS $P) ;;
    plainP)  r=$($T $H/bin/alg_time parametric_daqp $REPS $P) ;;
    degM)    export DEGPROF_REGLOG=$H/out/log/$1.$ALT.mplcp.log; r=$($T $H/bin/degen_profile mplcp $REPS $P); unset DEGPROF_REGLOG ;;
    degP)    export DEGPROF_REGLOG=$H/out/log/$1.$ALT.pd.log; r=$($T $H/bin/degen_profile parametric_daqp $REPS $P); unset DEGPROF_REGLOG ;;
  esac
  echo -e "$t\t$r" >> $TMP
done
echo -e "load1\t$(cut -d' ' -f1 /proc/loadavg)" >> $TMP
mv $TMP $OUT
