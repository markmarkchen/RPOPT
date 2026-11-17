#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=01:00:00 -J df_bis -o /scratch/negishi/hsuhsing/diag2f/logs/%x_%A_%a.out -e /scratch/negishi/hsuhsing/diag2f/logs/%x_%A_%a.err
set -euo pipefail
R=/scratch/negishi/hsuhsing/diag2f
read c p < <(sed -n "$((SLURM_ARRAY_TASK_ID+1))p" $R/bislist.txt)
export RAYON_NUM_THREADS=1
echo "node $(hostname -s) load $(cut -d' ' -f1-3 /proc/loadavg)"
echo "$c $p $($R/binbis/lemke_$c $R/prob/$p.json)"
