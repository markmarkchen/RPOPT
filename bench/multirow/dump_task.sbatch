#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J mr_dump -o /home/hsuhsing/rpopt/mr/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/mr/logs/%x_%A_%a.err
# usage: sbatch --array=0-N dump_task.sbatch <manifest>   (lines "<name> <path>"); MRDUMP lines to out/dump/<name>.err
set -euo pipefail
H=~/rpopt/mr
line=$(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
set -- $line; name=$1; path=$2
out=$H/out/dump; mkdir -p $out
[ -f $out/$name.done ] && exit 0
RAYON_NUM_THREADS=1 $H/bin/region_hash_dump mplcp $path > $out/$name.out 2> $out/$name.err
touch $out/$name.done
