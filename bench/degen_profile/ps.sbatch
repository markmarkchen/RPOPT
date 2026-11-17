#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:12:00 --exclude=a420 -J dgp_ps -o /home/hsuhsing/rpopt/degprof/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/degprof/logs/%x_%A_%a.err
# usage: sbatch --array=0-N ps.sbatch <manifest>   (line = "<problem> <alt>"). Presolve on against off (RPOPT_DEP_ROWS=1/0), same node, shuffled:
# alg_time mplcp and parametric_daqp each with the presolve on and off, degen_profile mplcp and parametric_daqp with it off, presolve_cost for the removed count.
set -euo pipefail
H=~/rpopt/degprof
export RAYON_NUM_THREADS=1
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
set -- $line
P=$H/probs/$1.json; ALT=$2
mkdir -p $H/out/ps
OUT=$H/out/ps/$1.$ALT.txt
[ -s $OUT ] && exit 0
TMP=$OUT.tmp; : > $TMP
echo -e "node\t$(hostname -s)\tload0\t$(cut -d' ' -f1 /proc/loadavg)" >> $TMP
ms=$($H/bin/alg_time mplcp 3 $P | awk '{print $4}')
reps=$(awk -v t=$ms 'BEGIN{print (t<0.4)?301:(t<4)?101:(t<40)?31:(t<150)?11:5}')
echo -e "reps\t$reps" >> $TMP
echo -e "removed\t$($H/bin/presolve_cost 3 $P 2>/dev/null | tail -1)" >> $TMP
order=$(printf "M1\nM0\nP1\nP0\nD0M\nD0P\n" | shuf --random-source=<(yes "$1$ALT"))
for t in $order; do
  case $t in
    M1)  r=$($H/bin/alg_time mplcp $reps $P) ;;
    M0)  r=$(RPOPT_DEP_ROWS=0 $H/bin/alg_time mplcp $reps $P) ;;
    P1)  r=$($H/bin/alg_time parametric_daqp $reps $P) ;;
    P0)  r=$(RPOPT_DEP_ROWS=0 $H/bin/alg_time parametric_daqp $reps $P) ;;
    D0M) r=$(RPOPT_DEP_ROWS=0 $H/bin/degen_profile mplcp $reps $P) ;;
    D0P) r=$(RPOPT_DEP_ROWS=0 $H/bin/degen_profile parametric_daqp $reps $P) ;;
  esac
  echo -e "$t\t$r" >> $TMP
done
mv $TMP $OUT
