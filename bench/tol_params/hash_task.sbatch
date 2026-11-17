#!/bin/bash
#SBATCH --job-name=tpf_hash
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=02:00:00
#SBATCH --output=/scratch/negishi/hsuhsing/tolparams/logs/%x_%A_%a.out
# usage: sbatch --array=a-b hash_task.sbatch <manifest> <outroot> [ENV=val ...]   manifest lines "<tag> <algorithm> <name> <path>"
# gate-profile region_hash (one solve per task): <outroot>/<algorithm>/<tag>/<name>.{out,sets}; skips finished tasks. CHUNK_OFF shifts the array index.
set -euo pipefail
W=/scratch/negishi/hsuhsing/tolparams
MAN=$1; ROOT=$2; shift 2
ENVS=("$@")
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $MAN)
tag=$1; alg=$2; name=$3; path=$4
out=$ROOT/$alg/$tag; mkdir -p $out
[ -s $out/$name.out ] && exit 0
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)"
env RAYON_NUM_THREADS=1 RPOPT_SETS_OUT=$out/$name.sets "${ENVS[@]}" $W/bin/$tag/gate/region_hash $alg $path > $out/$name.out.tmp
mv $out/$name.out.tmp $out/$name.out
