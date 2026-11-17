#!/bin/bash
#SBATCH --job-name=tpf_sv
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=02:00:00
#SBATCH --output=/scratch/negishi/hsuhsing/tolparams/logs/%x_%A_%a.out
# usage: sbatch --array=a-b sv_task.sbatch <tag> <manifest "problem variant"> <outdir> <basedir|-> [ENV=val ...]
# One solve of examples/scale_variants per task (RPOPT_TOL in the ENV list sets the tolerance groups). Variant `base`, or SV_DUMP=1, writes <outdir>/<name>__<variant>.sets;
# otherwise the solve is compared with <basedir>/<name>__base.sets and <outdir>/<name>__<variant>.diff lists LOST/GAINED sets with the QP verdict.
set -euo pipefail
W=/scratch/negishi/hsuhsing/tolparams
bin=$W/bin/$1/gate/scale_variants
MAN=$2; OUT=$3; BASE=$4
shift 4
ENVS=("$@")
LINE=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" "$MAN")
set -- $LINE
P=$1; V=$2
N=$(basename "$P" .json)
VT=$(echo "$V" | tr ':' '_')
mkdir -p "$OUT"
F=$OUT/${N}__${VT}
[ -s "$F.res" ] && exit 0
DUMP=0
for e in "${ENVS[@]}"; do [ "$e" = SV_DUMP=1 ] && DUMP=1; done
if [ "$V" = base ] || [ "$DUMP" = 1 ]; then ARGS="$P $V $F.sets"; else ARGS="$P $V $F.diff $BASE/${N}__base.sets"; fi
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)"
env RAYON_NUM_THREADS=1 "${ENVS[@]}" "$bin" $ARGS > "$F.res.tmp"
mv "$F.res.tmp" "$F.res"
