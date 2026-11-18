#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J rl_gate -o /home/hsuhsing/rpopt/rowlp-p1/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/rowlp-p1/logs/%x_%A_%a.err
# usage: [CHUNK_OFF=k] sbatch --array=0-N gate.sbatch <manifest>
# manifest line: "<hash|ws> <label> <name> <path or problem file> [variant]"; label = main (binary of main 507f59cc) or the MPLCP_ROWLP value (branch binary)
# writes out/gate/<kind>_<label>/<name>[.variant].{sets,out,err,node}
set -euo pipefail
H=~/rpopt/rowlp-p1
read -r kind lab name arg var < <(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $1)
d=$H/out/gate/${kind}_$lab; mkdir -p $d
tag=$name${var:+.$(echo $var | tr ': =/' '____')}
[ -s $d/$tag.out ] && exit 0
export RAYON_NUM_THREADS=1
if [ $lab = main ]; then S=main; elif [ $lab = def ]; then S=br; unset MPLCP_ROWLP MPLCP_ROWLP_MIN; else S=br; export MPLCP_ROWLP=$lab; fi
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)" > $d/$tag.node
if [ $kind = hash ]; then
  RPOPT_SETS_OUT=$d/$tag.sets $H/bin/region_hash_$S mplcp $arg > $d/$tag.out.tmp 2> $d/$tag.err
else
  $H/bin/walk_scale_$S $HOME/rpopt/walk-fix/probs/$arg $var $d/$tag.sets > $d/$tag.out.tmp 2> $d/$tag.err
fi
mv $d/$tag.out.tmp $d/$tag.out
