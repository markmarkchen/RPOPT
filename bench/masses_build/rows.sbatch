#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J mb_rows -o /home/hsuhsing/rpopt/masses-build/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/masses-build/logs/%x_%A_%a.err
# usage: sbatch --array=0-N rows.sbatch <manifest> [tag]   lines "<problem>"; box_rows_diff with RPOPT_GUARD_FRAC=inf: chain on every region against the shared builder on every region,
# rows matched per region, every difference tested by an exact LP. Two solves in one process (the example's design).
set -euo pipefail
H=~/rpopt/masses-build
TAG=${2:-g1}
problem=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $H/src/bench/masses_build/$1)
out=$H/out/rows; mkdir -p $out
[ -s $out/$problem.out ] && exit 0
export RAYON_NUM_THREADS=1 RPOPT_GUARD_FRAC=inf
$H/bin/box_rows_diff_$TAG $H/src/bench/problems_large/$problem.json > $out/$problem.out.tmp 2> $out/$problem.err
mv $out/$problem.out.tmp $out/$problem.out
