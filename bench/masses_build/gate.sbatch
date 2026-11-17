#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J mb_gate -o /home/hsuhsing/rpopt/masses-build/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/masses-build/logs/%x_%A_%a.err
# usage: sbatch --array=0-N gate.sbatch <manifest> [tag]   (CHUNK_OFF for lines beyond 1000)
# manifest line: "hash <name> <path> @<setting>" or "ws <name> <problem file> <variant> @<setting>"; setting def = default guard, inf = RPOPT_GUARD_FRAC=inf.
# Writes out/gate/<setting>/<kind>/<name>[.variant].{sets,out}: sorted active sets and the region_hash line (hash, count, time), one solve per task.
set -euo pipefail
H=~/rpopt/masses-build
TAG=${2:-g1}
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $H/src/bench/masses_build/$1)
set=${line##*@}; line=${line% @*}
read -r kind name arg var <<< "$line"
d=$H/out/gate/$set/$kind; mkdir -p $d
tag=$name${var:+.$(echo $var | tr ': =/' '____')}
[ -s $d/$tag.out ] && exit 0
export RAYON_NUM_THREADS=1
[ $set = inf ] && export RPOPT_GUARD_FRAC=inf
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)" > $d/$tag.node
if [ $kind = hash ]; then
  RPOPT_SETS_OUT=$d/$tag.sets $H/bin/region_hash_$TAG mplcp $arg > $d/$tag.out.tmp 2> $d/$tag.err
else
  $H/bin/walk_scale_$TAG $HOME/rpopt/walk-fix/probs/$arg $var $d/$tag.sets > $d/$tag.out.tmp 2> $d/$tag.err
fi
mv $d/$tag.out.tmp $d/$tag.out
