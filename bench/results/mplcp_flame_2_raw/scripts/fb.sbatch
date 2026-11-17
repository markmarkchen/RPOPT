#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=02:00:00 -J df_fb -o /scratch/negishi/hsuhsing/diag2f/logs/%x_%A_%a.out -e /scratch/negishi/hsuhsing/diag2f/logs/%x_%A_%a.err
set -euo pipefail
R=/scratch/negishi/hsuhsing/diag2f
p=$(sed -n "$((SLURM_ARRAY_TASK_ID+1))p" $R/fblist.txt)
export RAYON_NUM_THREADS=1
echo "node $(hostname -s) load $(cut -d' ' -f1-3 /proc/loadavg)" > $R/out/fb_$p.node
$R/bin/fb_diag $R/prob/$p.json > $R/out/fb_$p.md
echo "end load $(cut -d' ' -f1-3 /proc/loadavg)" >> $R/out/fb_$p.node
