#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:12:00 --exclude=a420 -J dgp_task -o /home/hsuhsing/rpopt/degprof/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/degprof/logs/%x_%A_%a.err
# usage: sbatch --array=0-N task.sbatch <manifest>   (line = "<problem> <alt>")
# One task = one (problem, alternation). Runs, in shuffled order on the same node: plain alg_time mplcp, plain alg_time parametric_daqp,
# plain alg_time mplcp again (A/A), degen_profile mplcp, degen_profile parametric_daqp. Output out/prof/<problem>.<alt>.txt (tab-separated tag, json/text).
set -euo pipefail
H=~/rpopt/degprof
export RAYON_NUM_THREADS=1
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
set -- $line
P=$H/probs/$1.json; ALT=$2
mkdir -p $H/out/prof
OUT=$H/out/prof/$1.$ALT.txt
[ -s $OUT ] && exit 0
TMP=$OUT.tmp; : > $TMP
echo -e "node\t$(hostname -s)\tload0\t$(cut -d' ' -f1 /proc/loadavg)" >> $TMP
ms=$($H/bin/alg_time mplcp 3 $P | awk '{print $4}')
reps=$(awk -v t=$ms 'BEGIN{print (t<0.4)?301:(t<4)?101:(t<40)?31:(t<150)?11:5}')
echo -e "reps\t$reps\tcal_ms\t$ms" >> $TMP
order=$(printf "plainM\nplainP\nplainM2\ndegM\ndegP\n" | shuf --random-source=<(yes "$1$ALT"))
for t in $order; do
  case $t in
    plainM)  r=$($H/bin/alg_time mplcp $reps $P) ;;
    plainM2) r=$($H/bin/alg_time mplcp $reps $P) ;;
    plainP)  r=$($H/bin/alg_time parametric_daqp $reps $P) ;;
    degM)    r=$($H/bin/degen_profile mplcp $reps $P) ;;
    degP)    r=$($H/bin/degen_profile parametric_daqp $reps $P) ;;
  esac
  echo -e "$t\t$r" >> $TMP
done
echo -e "load1\t$(cut -d' ' -f1 /proc/loadavg)" >> $TMP
mv $TMP $OUT
