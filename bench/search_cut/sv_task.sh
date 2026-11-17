#!/bin/bash
#SBATCH --job-name=sc_sv
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --exclude=a420
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=00:10:00
#SBATCH --output=/scratch/negishi/hsuhsing/search-cut/logs/%x_%A_%a.out
#SBATCH --error=/scratch/negishi/hsuhsing/search-cut/logs/%x_%A_%a.err
# usage: sbatch --array=0-N sv_task.sh <manifest>   lines "<label> <bin tag> <qr 0|1> <problem path> <variant> <basedir>"
# scale_variants (gate profile). variant base writes <out>/<name>__base.sets; any other variant writes <name>__<variant>.diff against <basedir>/<name>__base.sets.
set -euo pipefail
W=/scratch/negishi/hsuhsing/search-cut
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $W/$1)
label=$1; tag=$2; qr=$3; P=$4; V=$5; BASE=$6
N=$(basename $P .json)
VT=$(echo $V | tr ':' '_')
OUT=$W/out_sv/$label; mkdir -p $OUT
F=$OUT/${N}__${VT}
[ -s $F.res ] && exit 0
if [ "$V" = base ]; then ARGS="$P base $F.sets"; else ARGS="$P $V $F.diff $BASE/${N}__base.sets"; fi
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)"
MPLCP_QR=$qr RAYON_NUM_THREADS=1 $W/bin/$tag/gate/scale_variants $ARGS > $F.res.tmp
mv $F.res.tmp $F.res
