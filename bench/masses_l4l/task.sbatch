#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J masses-l4l -o /home/hsuhsing/rpopt/masses-l4l/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/masses-l4l/logs/%x_%A_%a.err
# usage: sbatch --array=0-14 task.sbatch <manifest>   (line = "<problem> <alt> <reps>")
# One task = one (problem, alternation) on one CPU, one node. In shuffled order, pinned with taskset: plain alg_time for mplcp (twice, the A/A pair) and
# parametric_daqp, then degen_profile for mplcp and parametric_daqp. Alternation 0 also writes the per-region logs (one extra solve per solver).
# Same format as bench/masses_profile/task.sbatch without combinatorial. Binaries: $H/bin/{alg_time,degen_profile} (copied from the bincache).
set -euo pipefail
H=~/rpopt/masses-l4l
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
echo -e "reps\t$REPS\tcal_ms\tgiven" >> $TMP
order=$(printf "plainM\nplainP\nplainM2\ndegM\ndegP\n" | shuf --random-source=<(yes "$1$ALT"))
for t in $order; do
  LOGM=""; LOGP=""
  if [ "$ALT" = "0" ]; then LOGM=$H/out/log/$1.mplcp.log; LOGP=$H/out/log/$1.pd.log; fi
  case $t in
    plainM)  r=$($T $H/bin/alg_time mplcp $REPS $P) ;;
    plainM2) r=$($T $H/bin/alg_time mplcp $REPS $P) ;;
    plainP)  r=$($T $H/bin/alg_time parametric_daqp $REPS $P) ;;
    degM)    if [ -n "$LOGM" ]; then export DEGPROF_REGLOG=$LOGM; fi; r=$($T $H/bin/degen_profile mplcp $REPS $P); unset DEGPROF_REGLOG ;;
    degP)    if [ -n "$LOGP" ]; then export DEGPROF_REGLOG=$LOGP; fi; r=$($T $H/bin/degen_profile parametric_daqp $REPS $P); unset DEGPROF_REGLOG ;;
  esac
  echo -e "$t\t$r" >> $TMP
done
echo -e "load1\t$(cut -d' ' -f1 /proc/loadavg)" >> $TMP
mv $TMP $OUT
