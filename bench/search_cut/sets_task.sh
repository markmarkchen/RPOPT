#!/bin/bash
#SBATCH --job-name=sc_sets
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --exclude=a420
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=00:10:00
#SBATCH --output=/scratch/negishi/hsuhsing/search-cut/logs/%x_%A_%a.out
#SBATCH --error=/scratch/negishi/hsuhsing/search-cut/logs/%x_%A_%a.err
# usage: sbatch --array=0-N sets_task.sh <manifest>   lines "<label> <bin tag main|q2> <qr 0|1> <name> <path>"
# gate-profile region_hash at the default row rounding (the hash includes float values) plus the sorted active sets; MPLCP_QR=<qr>.
set -euo pipefail
W=/scratch/negishi/hsuhsing/search-cut
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $W/$1)
label=$1; tag=$2; qr=$3; name=$4; path=$5
out=$W/out_sets/$label; mkdir -p $out
[ -s $out/$name.out ] && exit 0
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)"
MPLCP_QR=$qr MPLCP_L1_REPORT=1 RAYON_NUM_THREADS=1 RPOPT_SETS_OUT=$out/$name.sets $W/bin/$tag/gate/region_hash mplcp $path > $out/$name.out.tmp
mv $out/$name.out.tmp $out/$name.out
