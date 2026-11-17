#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J ss_cpi -o /home/hsuhsing/rpopt/ss/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/ss/logs/%x_%A_%a.err
set -euo pipefail
H=~/rpopt/ss
# manifest line: problem reps rounds algs...  (task = line (index / 5) + 1, alternation = index % 5)
read -r problem reps rounds algs < <(sed -n "$((SLURM_ARRAY_TASK_ID / 5 + 1))p" $1)
alt=$((SLURM_ARRAY_TASK_ID % 5))
out=$H/out/cpi_${SS_EVENTS//,/_}; mkdir -p $out
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)" > $out/$problem.$alt.node
RAYON_NUM_THREADS=1 $H/bin/ss_cpi $H/src/bench/problems_large/$problem.json $reps $rounds $algs > $out/$problem.$alt.txt
