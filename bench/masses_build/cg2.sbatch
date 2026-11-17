#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J mb_cg2 -o /home/hsuhsing/rpopt/masses-build/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/masses-build/logs/%x_%A_%a.err
# usage: sbatch --array=0-N cg2.sbatch <manifest> [tag]   lines "<solver> <problem> <guard fraction>"; callgrind of flame_solve_<tag> with RPOPT_GUARD_FRAC set
set -euo pipefail
H=~/rpopt/masses-build
TAG=${2:-g1}
read -r alg problem gfrac < <(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $H/src/bench/masses_build/$1)
out=$H/out/cg2; mkdir -p $out
l=$alg.$problem.g$gfrac
[ -s $out/$l.call ] && exit 0
export RAYON_NUM_THREADS=1 RPOPT_GUARD_FRAC=$gfrac
valgrind --tool=callgrind --callgrind-out-file=$out/$l.cg $H/bin/flame_solve_$TAG $alg $H/src/bench/problems_large/$problem.json > $out/$l.out 2> $out/$l.vg
callgrind_annotate --auto=no --inclusive=yes --threshold=100 $out/$l.cg > $out/$l.incl
callgrind_annotate --auto=no --tree=calling --threshold=100 $out/$l.cg > $out/$l.call.tmp
mv $out/$l.call.tmp $out/$l.call
