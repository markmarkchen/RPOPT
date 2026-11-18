#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J ld_hwall -o /home/hsuhsing/rpopt/loser-reprofile/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/loser-reprofile/logs/%x_%A_%a.err
# usage: sbatch --array=0-N hw_all.sbatch <manifest>   (line = "<problem> <alt> <winner algorithm> <small|large>")
# One task = one (problem, alternation), on one node, pinned to the task's core with taskset, in shuffled order:
#   small (mplcp solve up to 3 s): hw_profile for mplcp (M), mplcp again (M2, A/A) and the winner (W); repetitions from a 2-solve calibration.
#   large: M and W only, 1 repetition, no calibration (hw_profile does 1 warm-up + 3 counted solves per label).
# Output out/hwall/<problem>.<alt>.txt (tag, json).
set -euo pipefail
H=~/rpopt/loser-reprofile
export RAYON_NUM_THREADS=1
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
set -- $line
P=$H/probs/$1.json; ALT=$2; WIN=$3; MODE=$4
mkdir -p $H/out/hwall
OUT=$H/out/hwall/$1.$ALT.txt
[ -s $OUT ] && exit 0
TMP=$OUT.tmp; : > $TMP
CPU=$(taskset -pc $$ | sed 's/.*: //' | cut -d, -f1 | cut -d- -f1)
echo -e "node\t$(hostname -s)\tcpu\t$CPU\tload0\t$(cut -d' ' -f1 /proc/loadavg)" >> $TMP
if [ "$MODE" = "small" ]; then
  ms=$(taskset -c $CPU $H/bin/alg_time mplcp 2 $P | awk '{print $4}')
  reps=$(awk -v t=$ms 'BEGIN{print (t<0.4)?301:(t<4)?101:(t<40)?31:(t<150)?11:(t<1000)?5:(t<2500)?2:1}')
  echo -e "reps\t$reps\tcal_ms\t$ms" >> $TMP
  tags="M M2 W"
else
  reps=1
  echo -e "reps\t1\tcal_ms\tnone" >> $TMP
  tags="M W"
fi
order=$(for t in $tags; do echo $t; done | shuf --random-source=<(yes "$1$ALT"))
for t in $order; do
  case $t in
    M|M2) a=mplcp ;;
    W)    a=$WIN ;;
  esac
  r=$(taskset -c $CPU $H/bin/hw_profile $a $reps $P)
  echo -e "$t\t$r" >> $TMP
done
echo -e "load1\t$(cut -d' ' -f1 /proc/loadavg)" >> $TMP
mv $TMP $OUT
