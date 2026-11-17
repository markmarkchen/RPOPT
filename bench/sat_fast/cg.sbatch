#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J sf_cg -o /home/hsuhsing/rpopt/sf/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/sf/logs/%x_%A_%a.err
# usage: sbatch --array=0-N cg.sbatch <binary name> <manifest>; manifest line: problem dep(0|1) [env assignments]
set -euo pipefail
H=~/rpopt/sf
bin=$1
read -r problem dep rest < <(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $2)
P=$H/src/bench/problems_large/$problem.json
out=$H/out/cg_$bin; mkdir -p $out
l=$problem.dep$dep${rest:+.$(echo $rest | tr -c 'A-Za-z0-9=\n' _)}
[ -s $out/$l.annot ] && exit 0
export RAYON_NUM_THREADS=1 RPOPT_DEP_ROWS=$dep
[ -n "${rest:-}" ] && export $rest
valgrind --tool=callgrind --toggle-collect=timed_solve --callgrind-out-file=$out/$l.cg $H/bin/$bin mplcp $P > $out/$l.out 2> $out/$l.vg
callgrind_annotate --auto=yes --threshold=100 $out/$l.cg > $out/$l.annot.tmp
callgrind_annotate --auto=no --inclusive=yes --threshold=100 $out/$l.cg > $out/$l.incl
mv $out/$l.annot.tmp $out/$l.annot
