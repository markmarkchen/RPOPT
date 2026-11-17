#!/bin/bash
#SBATCH --job-name=st_sv
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=02:00:00
#SBATCH --output=/scratch/negishi/hsuhsing/scaletol/logs/%x_%A_%a.out
# usage: sbatch --array=a-b sv_task.sbatch <bins> <manifest "problem variant"> <outdir> <basedir|-> [ENV=val ...]
# One solve of examples/scale_variants per task. Variant `base`, or any variant with SV_DUMP=1, writes <outdir>/<name>__<variant>.sets;
# otherwise the solve is compared with <basedir>/<name>__base.sets (with SVCMP=variant: <basedir>/<name>__<variant>.sets) and
# <outdir>/<name>__<variant>.diff lists LOST/GAINED sets with the QP verdict. Skips tasks whose .res exists.
# CHUNK_OFF shifts the array index (MaxArraySize 1001).
set -euo pipefail
W=/scratch/negishi/hsuhsing/scaletol
bin=$W/bins/$1/scale_variants
MAN=$2; OUT=$3; BASE=$4
shift 4
ENVS=("$@")
LINE=$(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" "$MAN")
set -- $LINE
P=$1; V=$2
N=$(basename "$P" .json)
VT=$(echo "$V" | tr ':' '_')
mkdir -p "$OUT"
F=$OUT/${N}__${VT}
[ -s "$F.res" ] && exit 0
CMPKIND=base
DUMP=0
for e in "${ENVS[@]}"; do
  [ "$e" = SVCMP=variant ] && CMPKIND=$VT
  [ "$e" = SV_DUMP=1 ] && DUMP=1
done
if [ "$V" = base ] || [ "$DUMP" = 1 ]; then ARGS="$P $V $F.sets"; else ARGS="$P $V $F.diff $BASE/${N}__${CMPKIND}.sets"; fi
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)"
env "${ENVS[@]}" "$bin" $ARGS > "$F.res.tmp"
mv "$F.res.tmp" "$F.res"
