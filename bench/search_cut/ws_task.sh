#!/bin/bash
#SBATCH --job-name=sc_ws
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --exclude=a420
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=00:10:00
#SBATCH --output=/scratch/negishi/hsuhsing/search-cut/logs/%x_%A_%a.out
#SBATCH --error=/scratch/negishi/hsuhsing/search-cut/logs/%x_%A_%a.err
# usage: sbatch --array=0-N ws_task.sh <manifest>   lines "<label> <bin tag> <qr 0|1> <problem file under ~/rpopt/walk-fix/probs> <variant>"
# walk_scale (gate profile): one scaled solve per task; writes <out>/<name>.<variant>.res (RESULT line) and .sets
set -euo pipefail
W=/scratch/negishi/hsuhsing/search-cut
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $W/$1)
label=$1; tag=$2; qr=$3; prob=$4; var=$5
vt=$(echo "$var" | tr ': =/' '____')
name=$(basename "$prob" .json)
out=$W/out_ws/$label; mkdir -p $out
res=$out/$name.$vt
[ -s $res.res ] && exit 0
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)"
MPLCP_QR=$qr RAYON_NUM_THREADS=1 $W/bin/$tag/gate/walk_scale $HOME/rpopt/walk-fix/probs/$prob $var $res.sets > $res.res.tmp 2> $res.err
mv $res.res.tmp $res.res
