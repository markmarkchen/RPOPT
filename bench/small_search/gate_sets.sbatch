#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J ss_sets -o /home/hsuhsing/rpopt/ss/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/ss/logs/%x_%A_%a.err
# usage: sbatch --array=0-N ss_sets.sbatch <manifest>   lines "<label m0|m1> <name> <path>"; m1 sets MPLCP_EMPTY_MEMO=1
set -euo pipefail
H=~/rpopt/ss
read -r label name path < <(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $1)
out=$H/out/sets_$label; mkdir -p $out
[ -s $out/$name.out ] && exit 0
memo=0; [ $label = m1 ] && memo=1
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)"
MPLCP_EMPTY_MEMO=$memo MPLCP_L1_REPORT=1 RAYON_NUM_THREADS=1 RPOPT_SETS_OUT=$out/$name.sets $H/bin2/region_hash mplcp $path > $out/$name.out.tmp
mv $out/$name.out.tmp $out/$name.out
