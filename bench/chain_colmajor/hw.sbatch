#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J cm_hw -o /home/hsuhsing/rpopt/chain-colmajor/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/chain-colmajor/logs/%x_%A_%a.err
# usage: sbatch --array=0-N hw.sbatch <manifest>   (line = "<problem path> <reps> <alt>")
# One task = one (problem, alternation) on one core: hw_profile of main, main again (A/A) and the branch, in shuffled order. Output out/hw/<name>.<alt>.txt (tag, json).
set -euo pipefail
H=~/rpopt/chain-colmajor
export RAYON_NUM_THREADS=1
read -r P REPS ALT < <(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
n=$(basename $P .json); mkdir -p $H/out/hw
OUT=$H/out/hw/$n.$ALT.txt
[ -s $OUT ] && exit 0
TMP=$OUT.tmp; : > $TMP
CPU=$(taskset -pc $$ | sed 's/.*: //' | cut -d, -f1 | cut -d- -f1)
echo -e "node\t$(hostname -s)\tcpu\t$CPU\tload0\t$(cut -d' ' -f1 /proc/loadavg)" >> $TMP
order=$(for t in main main2 br; do echo $t; done | shuf --random-source=<(yes "$n$ALT"))
for t in $order; do
  b=$t; [ $t = main2 ] && b=main
  r=$(taskset -c $CPU $H/bin/hw_profile_$b mplcp $REPS $P)
  echo -e "$t\t$r" >> $TMP
done
mv $TMP $OUT
