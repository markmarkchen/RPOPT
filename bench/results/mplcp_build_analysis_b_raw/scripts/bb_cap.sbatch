#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -o /scratch/negishi/hsuhsing/buildan_b/logs/%x_%A_%a.out -e /scratch/negishi/hsuhsing/buildan_b/logs/%x_%A_%a.err
# array over caplist.txt lines: "<tag> <algorithm> <problem>"
set -euo pipefail
D=/scratch/negishi/hsuhsing/buildan_b
read tag alg prob < <(sed -n "$((SLURM_ARRAY_TASK_ID+1))p" $D/caplist.txt)
export RAYON_NUM_THREADS=1
mkdir -p $D/dump
[ -s $D/dump/$tag.counts.tsv ] && exit 0
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)"
timeout 540 $D/bin/kdump_capture $alg /scratch/negishi/hsuhsing/diag2f/prob/$prob.json $D/dump $tag
