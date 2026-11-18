#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:12:00 --exclude=a420 -J ld_hw -o /home/hsuhsing/rpopt/loser-reprofile/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/loser-reprofile/logs/%x_%A_%a.err
# usage: sbatch --array=0-N hw.sbatch <manifest>   (line = "<problem> <alt> <extra algorithm or ->")
# One task = one (problem, alternation). On one node, pinned to the task's core with taskset, in shuffled order: hw_profile for mplcp, mplcp again (A/A),
# parametric_daqp and the extra winner (combinatorial on masses, combinatorial_graph on pop_021, pop_010, pop_059). Output out/hw/<problem>.<alt>.txt (tag, json).
set -euo pipefail
H=~/rpopt/loser-reprofile
export RAYON_NUM_THREADS=1
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
set -- $line
P=$H/probs/$1.json; ALT=$2; X=$3
mkdir -p $H/out/hw
OUT=$H/out/hw/$1.$ALT.txt
[ -s $OUT ] && exit 0
TMP=$OUT.tmp; : > $TMP
CPU=$(taskset -pc $$ | sed 's/.*: //' | cut -d, -f1 | cut -d- -f1)
echo -e "node\t$(hostname -s)\tcpu\t$CPU\tload0\t$(cut -d' ' -f1 /proc/loadavg)" >> $TMP
ms=$(taskset -c $CPU $H/bin/alg_time mplcp 2 $P | awk '{print $4}')
reps=$(awk -v t=$ms 'BEGIN{print (t<0.4)?301:(t<4)?101:(t<40)?31:(t<150)?11:(t<1000)?5:(t<2500)?2:1}')
echo -e "reps\t$reps\tcal_ms\t$ms" >> $TMP
tags="M M2 P"; [ "$X" != "-" ] && tags="$tags X"
order=$(for t in $tags; do echo $t; done | shuf --random-source=<(yes "$1$ALT"))
for t in $order; do
  case $t in
    M|M2) a=mplcp ;;
    P)    a=parametric_daqp ;;
    X)    a=$X ;;
  esac
  r=$(taskset -c $CPU $H/bin/hw_profile $a $reps $P)
  echo -e "$t\t$r" >> $TMP
done
echo -e "load1\t$(cut -d' ' -f1 /proc/loadavg)" >> $TMP
mv $TMP $OUT
