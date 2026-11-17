#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J mr_gate -o /home/hsuhsing/rpopt/mr/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/mr/logs/%x_%A_%a.err
# usage: sbatch --array=0-N gate_task.sbatch <binary suffix> <manifest>   lines "<m1|m2> <name> <path>" (CHUNK_OFF shifts the line)
#   m1: MPLCP_MULTIROW=1 (the skip), m2: MPLCP_MULTIROW=2 (the audit: walk runs, violations are counted, the sets are the baseline's)
#   writes out/gate_<mode>/<name>.{out,err,sets}; stderr holds MRSTATS and MRVIOL lines
set -euo pipefail
H=~/rpopt/mr
read -r mode name path < <(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $2)
out=$H/out/gate_$mode; mkdir -p $out
[ -s $out/$name.out ] && exit 0
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)"
v=${mode#m}
MPLCP_MULTIROW=$v MPLCP_L1_REPORT=1 RAYON_NUM_THREADS=1 RPOPT_SETS_OUT=$out/$name.sets $H/bin/region_hash_$1 mplcp $path > $out/$name.out.tmp 2> $out/$name.err
mv $out/$name.out.tmp $out/$name.out
