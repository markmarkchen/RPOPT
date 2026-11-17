#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:12:00 --exclude=a420 -J mp_task -o /home/hsuhsing/rpopt/massprof/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/massprof/logs/%x_%A_%a.err
# usage: sbatch --array=0-N task.sbatch <manifest>   (line = "<problem> <alt> <reps or 0 to calibrate>")
# One task = one (problem, alternation). Runs, in shuffled order on the same node and pinned to the task's CPU: plain alg_time for mplcp (twice, the A/A pair),
# parametric_daqp and combinatorial, then degen_profile for the three. Alternation 0 also writes the per-region logs (one extra solve per solver, mplcp and pd).
# Output out/prof/<problem>.<alt>.txt (tab-separated tag, text or json), logs out/log/<problem>.<tag>.log.
set -euo pipefail
H=~/rpopt/massprof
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
if [ "$REPS" = "0" ]; then
  ms=$($T $H/bin/alg_time mplcp 3 $P | awk '{print $4}')
  REPS=$(awk -v t=$ms 'BEGIN{print (t<0.4)?301:(t<4)?101:(t<40)?31:(t<150)?11:5}')
  echo -e "reps\t$REPS\tcal_ms\t$ms" >> $TMP
else
  echo -e "reps\t$REPS\tcal_ms\tgiven" >> $TMP
fi
order=$(printf "plainM\nplainP\nplainC\nplainM2\ndegM\ndegP\ndegC\n" | shuf --random-source=<(yes "$1$ALT"))
for t in $order; do
  LOGM=""; LOGP=""
  if [ "$ALT" = "0" ]; then LOGM=$H/out/log/$1.mplcp.log; LOGP=$H/out/log/$1.pd.log; fi
  case $t in
    plainM)  r=$($T $H/bin/alg_time mplcp $REPS $P) ;;
    plainM2) r=$($T $H/bin/alg_time mplcp $REPS $P) ;;
    plainP)  r=$($T $H/bin/alg_time parametric_daqp $REPS $P) ;;
    plainC)  r=$($T $H/bin/alg_time combinatorial $REPS $P) ;;
    degM)    if [ -n "$LOGM" ]; then export DEGPROF_REGLOG=$LOGM; fi; r=$($T $H/bin/degen_profile mplcp $REPS $P); unset DEGPROF_REGLOG ;;
    degP)    if [ -n "$LOGP" ]; then export DEGPROF_REGLOG=$LOGP; fi; r=$($T $H/bin/degen_profile parametric_daqp $REPS $P); unset DEGPROF_REGLOG ;;
    degC)    r=$($T $H/bin/degen_profile combinatorial $REPS $P) ;;
  esac
  echo -e "$t\t$r" >> $TMP
done
echo -e "load1\t$(cut -d' ' -f1 /proc/loadavg)" >> $TMP
mv $TMP $OUT
