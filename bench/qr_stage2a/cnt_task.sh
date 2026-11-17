#!/bin/bash
#SBATCH --job-name=q2_cnt
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=03:00:00
#SBATCH --output=/scratch/negishi/hsuhsing/qr-stage2a/logs/%x_%A_%a.out
#SBATCH --error=/scratch/negishi/hsuhsing/qr-stage2a/logs/%x_%A_%a.err
# usage: sbatch --array=0-N cnt_task.sh <manifest>   lines "<label off|on> <qr 0|1> <name> <path>"
# region_hash built with --features radius_split (gate profile), MPLCP_L1_REPORT=1: decisions by the QR, data-route fallbacks, refusals by reason, the rank-1 cost counters.
set -euo pipefail
W=/scratch/negishi/hsuhsing/qr-stage2a
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $W/$1)
label=$1; qr=$2; name=$3; path=$4
out=$W/out_cnt/$label; mkdir -p $out
[ -s $out/$name.out ] && exit 0
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)"
MPLCP_QR=$qr MPLCP_L1_REPORT=1 RAYON_NUM_THREADS=1 $W/bin/q2/gate_rs/region_hash mplcp $path > $out/$name.out.tmp
mv $out/$name.out.tmp $out/$name.out
