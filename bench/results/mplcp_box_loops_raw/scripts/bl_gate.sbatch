#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -o /scratch/negishi/hsuhsing/boxloops/logs/%x_%A_%a.out -e /scratch/negishi/hsuhsing/boxloops/logs/%x_%A_%a.err
# bit-identity gate. usage: sbatch -J bl_gate --array=0-N --export=ALL,MAN=gate_man.txt bl_gate.sbatch
# manifest line: "rh <tag> <algorithm> <name> <path>"  : region_hash <algorithm> <path> (hash line plus sorted sets) -> out/gate/<tag>/<algorithm>/<name>.{out,sets}
#                "ws <tag> <problem file> <variant>"  : walk_scale (50 variants), output -> out/gate/<tag>/ws/<name>.<variant>.{res,sets}
# a run that hits the 10-minute cap leaves a .dnf marker (the same on both sides is a DNF, not a difference)
set -euo pipefail
D=/scratch/negishi/hsuhsing/boxloops
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID+1))p" $D/$MAN)
kind=$1; tag=$2
export RAYON_NUM_THREADS=1
if [ $kind = rh ]; then
  alg=$3; name=$4; path=$5
  out=$D/out/gate/$tag/$alg; mkdir -p $out
  [ -s $out/$name.out ] && exit 0
  [ -e $out/$name.dnf ] && exit 0
  if RPOPT_SETS_OUT=$out/$name.sets timeout 560 $D/bin/$tag/region_hash $alg $path > $out/$name.out.tmp; then mv $out/$name.out.tmp $out/$name.out; else touch $out/$name.dnf; fi
else
  prob=$3; var=$4
  vt=$(echo "$var" | tr ': =/' '____'); name=$(basename "$prob" .json)
  out=$D/out/gate/$tag/ws; mkdir -p $out
  res=$out/$name.$vt
  [ -s $res.res ] && exit 0
  [ -e $res.dnf ] && exit 0
  if timeout 560 $D/bin/$tag/walk_scale $HOME/rpopt/walk-fix/probs/$prob $var $res.sets > $res.res.tmp 2> $res.err; then mv $res.res.tmp $res.res; else touch $res.dnf; fi
fi
