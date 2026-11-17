#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J ss_cnt2 -o /home/hsuhsing/rpopt/ss/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/ss/logs/%x_%A_%a.err
set -euo pipefail
H=~/rpopt/ss
read -r solver problem < <(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
P=$H/src/bench/problems_large/$problem.json
out=$H/out/cnt; mkdir -p $out
RAYON_NUM_THREADS=1 $H/bin/lp_census2 --pair $P $solver > $out/cen2.$solver.$problem.json 2> $out/cen2.$solver.$problem.err
