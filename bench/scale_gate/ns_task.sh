#!/bin/bash
#SBATCH --job-name=ns_task
#SBATCH --account=rkhir
#SBATCH --partition=cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=00:40:00
#SBATCH --output=/scratch/negishi/hsuhsing/num-scale/logs/%x_%A_%a.out
#SBATCH --error=/scratch/negishi/hsuhsing/num-scale/logs/%x_%A_%a.err
# usage: sbatch --array=.. ns_task.sh <manifest> <tag> <outdir> <basedir> ; manifest line: <problem_path> <variant>
set -euo pipefail
MAN=$1; TAG=$2; OUT=$3; BASE=$4
W=/scratch/negishi/hsuhsing/num-scale
LINE=$(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $MAN)
set -- $LINE
P=$1; V=$2
N=$(basename $P .json)
VT=$(echo $V | tr ':' '_')
mkdir -p $OUT
F=$OUT/${N}__${VT}
[ -s $F.res ] && exit 0
if [ "$V" = base ]; then ARGS="$P base $F.sets"; else ARGS="$P $V $F.diff $BASE/${N}__base.sets"; fi
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)"
$W/bin/$TAG/scale_variants $ARGS > $F.res.tmp
mv $F.res.tmp $F.res
grep -c RESULT $F.res
