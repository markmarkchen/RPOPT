#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J ss_cgw -o /home/hsuhsing/rpopt/ss/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/ss/logs/%x_%A_%a.err
set -euo pipefail
H=~/rpopt/ss
read -r solver problem < <(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
P=$H/src/bench/problems_large/$problem.json
out=$H/out/cgw; mkdir -p $out
l=$solver.$problem
[ -s $out/$l.incl ] && exit 0
RAYON_NUM_THREADS=1 valgrind --tool=callgrind --toggle-collect=timed_solve --callgrind-out-file=$out/$l.cg $H/bin/ss_warm $solver $P > $out/$l.out 2> $out/$l.vg
callgrind_annotate --auto=no --inclusive=yes --threshold=100 $out/$l.cg > $out/$l.incl.tmp
callgrind_annotate --auto=no --threshold=100 $out/$l.cg > $out/$l.excl
mv $out/$l.incl.tmp $out/$l.incl
