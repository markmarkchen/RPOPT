#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J sf_gate -o /home/hsuhsing/rpopt/sf/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/sf/logs/%x_%A_%a.err
# usage: sbatch --array=0-N gate.sbatch <binary suffix> <manifest>
# manifest line: "<hash|ws> <sf 0|1> <dep 0|1> <name> <path or problem file> [variant]"; writes out/gate_<suffix>/<kind>_sf<sf>_dep<dep>/<name>[.variant].{sets,out}
set -euo pipefail
H=~/rpopt/sf
S=$1
read -r kind sf dep name arg var < <(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $2)
d=$H/out/gate_$S/${kind}_sf${sf}_dep${dep}; mkdir -p $d
tag=$name${var:+.$(echo $var | tr ': =/' '____')}
[ -s $d/$tag.out ] && exit 0
export RAYON_NUM_THREADS=1 MPLCP_SATFAST=$sf RPOPT_DEP_ROWS=$dep
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)" > $d/$tag.node
if [ $kind = hash ]; then
  RPOPT_SETS_OUT=$d/$tag.sets $H/bin/region_hash_$S mplcp $arg > $d/$tag.out.tmp 2> $d/$tag.err
else
  $H/bin/walk_scale_$S $HOME/rpopt/walk-fix/probs/$arg $var $d/$tag.sets > $d/$tag.out.tmp 2> $d/$tag.err
fi
mv $d/$tag.out.tmp $d/$tag.out
