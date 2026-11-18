#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J rl_dump -o /home/hsuhsing/rpopt/rowlp-p1/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/rowlp-p1/logs/%x_%A_%a.err
# usage: sbatch --array=0-2 dump.sbatch   verify mode (MPLCP_ROWLP=5) on the walk variants with decided disagreements; each disagreeing LP is dumped to out/dump/<tag>.jsonl
set -euo pipefail
H=~/rpopt/rowlp-p1
export RAYON_NUM_THREADS=1
n=(masses3_N6 masses4_N3 masses5_N3)
i=${n[$SLURM_ARRAY_TASK_ID]}
mkdir -p $H/out/dump
rm -f $H/out/dump/$i.theta_1e3.jsonl
MPLCP_ROWLP=5 MPLCP_ROWLP_DUMP=$H/out/dump/$i.theta_1e3.jsonl $H/bin/walk_scale_br $HOME/rpopt/walk-fix/probs/$i.json theta:1e3 $H/out/dump/$i.sets > $H/out/dump/$i.out
