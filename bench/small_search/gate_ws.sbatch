#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J ss_ws -o /home/hsuhsing/rpopt/ss/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/ss/logs/%x_%A_%a.err
# usage: sbatch --array=0-N ss_ws.sbatch <manifest>   lines "<label m0|m1> <problem file under ~/rpopt/walk-fix/probs> <variant>"
set -euo pipefail
H=~/rpopt/ss
read -r label prob var < <(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
vt=$(echo "$var" | tr ': =/' '____')
name=$(basename "$prob" .json)
out=$H/out/ws_$label; mkdir -p $out
res=$out/$name.$vt
[ -s $res.res ] && exit 0
memo=0; [ $label = m1 ] && memo=1
MPLCP_EMPTY_MEMO=$memo RAYON_NUM_THREADS=1 $H/bin2/walk_scale $HOME/rpopt/walk-fix/probs/$prob $var $res.sets > $res.res.tmp 2> $res.err
mv $res.res.tmp $res.res
