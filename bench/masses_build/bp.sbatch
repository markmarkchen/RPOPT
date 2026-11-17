#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J mb_bp -o /home/hsuhsing/rpopt/masses-build/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/masses-build/logs/%x_%A_%a.err
# usage: sbatch --array=0-N bp.sbatch <manifest>   lines "<solver> <problem>"; release build_profile (radius_split timers), 1 solve
set -euo pipefail
H=~/rpopt/masses-build
read -r alg problem < <(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $H/src/bench/masses_build/$1)
out=$H/out/bp; mkdir -p $out
[ -s $out/$alg.$problem.json ] && exit 0
export RAYON_NUM_THREADS=1
$H/bin/build_profile $alg 1 $H/src/bench/problems_large/$problem.json > $out/$alg.$problem.json.tmp
mv $out/$alg.$problem.json.tmp $out/$alg.$problem.json
