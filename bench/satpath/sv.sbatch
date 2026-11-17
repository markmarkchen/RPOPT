#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J sp_sv -o /home/hsuhsing/rpopt/sp/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/sp/logs/%x_%A_%a.err
# usage: sbatch --array=0-N sv.sbatch <suffix> <mode> <manifest "problem variant">   (the base line of a problem must have run, in its own array, first)
# scale_variants of one (problem, variant) with MPLCP_SATPATH=<mode>; out/sv_<suffix>/m<mode>/<name>__<variant>.{sets,diff,res}
set -euo pipefail
H=~/rpopt/sp
S=$1; M=$2
read -r P V < <(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $3)
N=$(basename $P .json); VT=$(echo $V | tr ':' '_')
O=$H/out/sv_$S/m$M; mkdir -p $O
F=$O/${N}__${VT}
[ -s $F.res ] && exit 0
if [ $V = base ]; then ARGS="$P $V $F.sets"; else ARGS="$P $V $F.diff $O/${N}__base.sets"; fi
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)" > $F.node
env RAYON_NUM_THREADS=1 MPLCP_SATPATH=$M $H/bin/scale_variants_$S $ARGS > $F.res.tmp
mv $F.res.tmp $F.res
