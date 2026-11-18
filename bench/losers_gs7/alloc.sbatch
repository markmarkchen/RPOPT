#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J ld_alloc -o /home/hsuhsing/rpopt/loser-reprofile/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/loser-reprofile/logs/%x_%A_%a.err
# usage: sbatch --array=0-N alloc.sbatch <manifest>   (line = "<problem> <algorithm>")  One counted solve per task; output out/alloc/<problem>.<algorithm>.json
set -euo pipefail
H=~/rpopt/loser-reprofile
export RAYON_NUM_THREADS=1
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
set -- $line
mkdir -p $H/out/alloc
O=$H/out/alloc/$1.$2.json
[ -s $O ] && exit 0
$H/bin/alloc_profile $2 $H/probs/$1.json > $O.tmp
mv $O.tmp $O
