#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J sat_task -o /home/hsuhsing/rpopt/sat/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/sat/logs/%x_%A_%a.err
# usage: sbatch --array=0-N task.sbatch sets|ws <manifest> [chunk offset in CHUNK_OFF]
#   sets: lines "<name> <path>"        -> region_hash mplcp (sat_census build), stdout .out, stderr .err (one SATC line)
#   ws:   lines "<problem file> <variant>" under ~/rpopt/walk-fix/probs -> walk_scale
set -euo pipefail
H=~/rpopt/sat
kind=$1
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $2)
out=$H/out/$kind; mkdir -p $out
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)"
if [ $kind = sets ]; then
  set -- $line; name=$1; path=$2
  [ -s $out/$name.err ] && grep -q '^SATC' $out/$name.err && exit 0
  RAYON_NUM_THREADS=1 MPLCP_L1_REPORT=1 $H/bin/region_hash mplcp $path > $out/$name.out.tmp 2> $out/$name.err.tmp
  mv $out/$name.out.tmp $out/$name.out; mv $out/$name.err.tmp $out/$name.err
else
  set -- $line; prob=$1; var=$2
  vt=$(echo "$var" | tr ': =/' '____'); name=$(basename "$prob" .json)
  res=$out/$name.$vt
  [ -s $res.err ] && grep -q '^SATC' $res.err && exit 0
  RAYON_NUM_THREADS=1 $H/bin/walk_scale $HOME/rpopt/walk-fix/probs/$prob $var $res.sets > $res.res.tmp 2> $res.err.tmp
  mv $res.res.tmp $res.res; mv $res.err.tmp $res.err
fi
