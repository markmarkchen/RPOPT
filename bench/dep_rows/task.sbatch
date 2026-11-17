#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J dd_task -o /home/hsuhsing/rpopt/dd/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/dd/logs/%x_%A_%a.err
# usage: sbatch --array=0-N task.sbatch <kind> <manifest>   (CHUNK_OFF shifts the line)
#   time: lines "<problem> <alt> <reps> <entryA> <entryB>" -> time_task.py
#   cens: lines "<problem> <variant> <dep 0|1>" -> gap_ledger mplcp (radius_split build), stdout/stderr kept
#   hash: lines "<name> <path> <dep 0|1>" -> region_hash mplcp, sorted sets in out/hash/<name>.<dep>.sets
#   eps:  lines "<name> <path> <eps>" -> dep_rows at margin eps
#   det:  lines "<name> <path>" -> dep_rows (detection and its time)
set -euo pipefail
H=~/rpopt/dd
kind=$1
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $2)
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)"
set +u; source /etc/profile.d/modules.sh; module load conda; conda activate cplex_py310; set -u
export RAYON_NUM_THREADS=1
set -- $line
case $kind in
  time) python $H/time_task.py "$@" ;;
  cens)
    out=$H/out/cens; mkdir -p $out; n=$1__$2.d$3
    [ -s $out/$n.out ] && exit 0
    RPOPT_DEP_ROWS=$3 $H/bin/gap_ledger_${GSUF:-rs2} mplcp $H/prob/$1__$2.json > $out/$n.out.tmp 2> $out/$n.err
    mv $out/$n.out.tmp $out/$n.out ;;
  hash)
    out=$H/out/hash; mkdir -p $out; n=$1.d$3
    [ -s $out/$n.out ] && exit 0
    RPOPT_DEP_ROWS=$3 RPOPT_SETS_OUT=$out/$n.sets timeout 540 $H/bin/region_hash_${BSUF:-rel3} mplcp $2 > $out/$n.out.tmp 2> $out/$n.err
    mv $out/$n.out.tmp $out/$n.out ;;
  det)
    out=$H/out/det; mkdir -p $out
    [ -s $out/$1.out ] && exit 0
    $H/bin/dep_rows_${BSUF:-rel3} $2 > $out/$1.out.tmp 2> $out/$1.err
    mv $out/$1.out.tmp $out/$1.out ;;
  eps)
    out=$H/out/eps; mkdir -p $out
    [ -s $out/$1.$3.out ] && exit 0
    RPOPT_DEP_EPS=$3 $H/bin/dep_rows_${BSUF:-rel3} $2 > $out/$1.$3.out.tmp 2> $out/$1.$3.err
    mv $out/$1.$3.out.tmp $out/$1.$3.out ;;
esac
