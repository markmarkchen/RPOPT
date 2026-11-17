#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J gs6_time -o /home/hsuhsing/rpopt/gs6/logs/time_%A_%a.out -e /home/hsuhsing/rpopt/gs6/logs/time_%A_%a.err
# usage: sbatch --array=0-N time.sbatch <manifest>
set -euo pipefail
set +u; source /etc/profile.d/modules.sh; module load conda; conda activate cplex_py310; set -u
R=~/rpopt/gs6
BIN=~/rpopt/bincache/src-c5f9da807da5-lock-049f3bfd-ex-24f887ee37cd/release
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID+1))p" $1)
f=$R/time_out/$1.$4.$5.json
[ -s "$f" ] && { echo skip; exit 0; }
python $R/time_task.py $BIN $1 $2 $3 $4 $5 | cut -c1-300
