#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J pc_task -o /home/hsuhsing/rpopt/presolve-census/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/presolve-census/logs/%x_%A_%a.err
# usage: sbatch --array=0-N task.sbatch <manifest>   manifest lines: "<name> <path> <variant>"; one task per program, one output file each, skipped when it ends in DONE
set -euo pipefail
H=~/rpopt/presolve-census
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $1)
set -- $line
tag=$(echo "$3" | tr ':' '_')
out=$H/out; mkdir -p $out
f=$out/$1.$tag.txt
[ -s $f ] && grep -q '^DONE' $f && exit 0
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)" > $f.tmp
timeout 570 $H/bin/presolve_census $2 $3 >> $f.tmp 2> $f.err || echo "EXIT $?" >> $f.tmp
mv $f.tmp $f
