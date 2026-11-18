#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J sf_gate -o /home/hsuhsing/rpopt/sat-fast-on/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/sat-fast-on/logs/%x_%A_%a.err
# usage: [CHUNK_OFF=k] sbatch --array=0-N gate.sbatch <manifest>
# writes out/gate/<kind>_<label>/<name>[.variant].{sets,out,err,node}
# labels: main (099a51eb), br (this branch, default MPLCP_SATFAST), aud (this branch, MPLCP_SATFAST=2: every elided facet also run with the full scan and asserted identical)
set -euo pipefail
H=~/rpopt/sat-fast-on
read -r kind lab name arg var < <(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $1)
d=$H/out/gate/${kind}_$lab; mkdir -p $d
tag=$name${var:+.$(echo $var | tr ': =/' '____')}
[ -s $d/$tag.out ] && exit 0
export RAYON_NUM_THREADS=1
S=$lab; if [ $lab = aud ]; then S=br; export MPLCP_SATFAST=2; fi
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)" > $d/$tag.node
if [ $kind = hash ]; then
  RPOPT_SETS_OUT=$d/$tag.sets $H/bin/region_hash_$S mplcp $arg > $d/$tag.out.tmp 2> $d/$tag.err
else
  $H/bin/walk_scale_$S $HOME/rpopt/walk-fix/probs/$arg $var $d/$tag.sets > $d/$tag.out.tmp 2> $d/$tag.err
fi
mv $d/$tag.out.tmp $d/$tag.out
