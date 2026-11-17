#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J ss_cgw2 -o /home/hsuhsing/rpopt/ss/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/ss/logs/%x_%A_%a.err
# usage: sbatch --array=0-N ss_cgw2.sbatch <manifest>   lines "<solver> <problem> <memo 0|1>"; warm solve under callgrind, bin2
set -euo pipefail
H=~/rpopt/ss
read -r solver problem memo < <(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
P=$H/src/bench/problems_large/$problem.json
out=$H/out/cgw2; mkdir -p $out
l=$solver.$problem.m$memo
[ -s $out/$l.vg ] && exit 0
MPLCP_EMPTY_MEMO=$memo RAYON_NUM_THREADS=1 valgrind --tool=callgrind --toggle-collect=timed_solve --callgrind-out-file=$out/$l.cg $H/bin2/ss_warm $solver $P > $out/$l.out 2> $out/$l.vg
callgrind_annotate --auto=no --inclusive=yes --threshold=100 $out/$l.cg > $out/$l.incl
