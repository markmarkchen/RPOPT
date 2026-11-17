#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -o /scratch/negishi/hsuhsing/boxloops/logs/%x_%A_%a.out -e /scratch/negishi/hsuhsing/boxloops/logs/%x_%A_%a.err
# array over cap_man.txt lines: "<name> <problem path>"; mplcp capture (box and rows kernels)
set -euo pipefail
D=/scratch/negishi/hsuhsing/boxloops
read name path < <(sed -n "$((SLURM_ARRAY_TASK_ID+1))p" $D/cap_man.txt)
export RAYON_NUM_THREADS=1
mkdir -p $D/dump
[ -s $D/dump/$name.counts.tsv ] && exit 0
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)"
timeout 540 $D/bin/base/kdump_capture mplcp $path $D/dump $name
