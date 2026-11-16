#!/bin/bash
#SBATCH --job-name=c6_run
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --output=/home/hsuhsing/rpopt/census-6a4/logs/%x_%A_%a.out
#SBATCH --error=/home/hsuhsing/rpopt/census-6a4/logs/%x_%A_%a.err
# array 0..3: (problem, build) = 0 masses4_N5 census, 1 masses5_N4 census, 2 masses4_N5 radius_split, 3 masses5_N4 radius_split
set -euo pipefail
R=$HOME/rpopt/census-6a4
cd "$R/src"
export RAYON_NUM_THREADS=1
case $SLURM_ARRAY_TASK_ID in
  0) p=masses4_N5; b=census ;;
  1) p=masses5_N4; b=census ;;
  2) p=masses4_N5; b=split ;;
  3) p=masses5_N4; b=split ;;
esac
out=$R/out/${p}_${b}
mkdir -p "$R/out"
echo "node $(hostname -s) load $(cut -d' ' -f1-3 /proc/loadavg)" > $out.node
if [ $b = census ]; then
  "$R/bins/lp_census" --problems $p --algs mplcp --highdim --timeout 5000 > $out.md
else
  "$R/bins/profile_split_rs" bench/problems_large/$p.json > $out.json
fi
echo "end load $(cut -d' ' -f1-3 /proc/loadavg)" >> $out.node
