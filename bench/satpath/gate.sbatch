#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J sp_gate -o /home/hsuhsing/rpopt/sp/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/sp/logs/%x_%A_%a.err
# usage: sbatch --array=0-N gate.sbatch <binary suffix> <manifest>
# manifest line: "<hash|ws> <mode> <name> <path or problem file> [variant]"; mode = "<satpath>[:<stage2 mask>[:<stress>]]"
# writes out/gate_<suffix>/<kind>_m<mode with : as _>/<name>[.variant].{sets,out,err}
set -euo pipefail
H=~/rpopt/sp
S=$1
read -r kind mode name arg var < <(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $2)
IFS=: read -r m0 m1 m2 <<< "$mode"
d=$H/out/gate_$S/${kind}_m${mode//:/_}; mkdir -p $d
tag=$name${var:+.$(echo $var | tr ': =/' '____')}
[ -s $d/$tag.out ] && exit 0
export RAYON_NUM_THREADS=1 MPLCP_SATPATH=$m0 MPLCP_SATSTAGE2=${m1:-0}
[ -n "${m2:-}" ] && export MPLCP_SATSTRESS=$m2
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)" > $d/$tag.node
if [ $kind = hash ]; then
  RPOPT_SETS_OUT=$d/$tag.sets $H/bin/region_hash_$S mplcp $arg > $d/$tag.out.tmp 2> $d/$tag.err
else
  $H/bin/walk_scale_$S $HOME/rpopt/walk-fix/probs/$arg $var $d/$tag.sets > $d/$tag.out.tmp 2> $d/$tag.err
fi
mv $d/$tag.out.tmp $d/$tag.out
