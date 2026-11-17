#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J sp_time -o /home/hsuhsing/rpopt/sp/logs/time_%A_%a.out -e /home/hsuhsing/rpopt/sp/logs/time_%A_%a.err
# usage: sbatch --array=0-N time.sbatch <suffix> <manifest>; manifest line: <problem path> <reps> <alt> <labels>
set -euo pipefail
H=~/rpopt/sp
S=$1
set -- $S $(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $2)
f=$H/out/time_$1/$(basename $2 .json).$4.$(echo $5 | tr '#' b).json
[ -s "$f" ] && { echo skip; exit 0; }
set +u; source /etc/profile.d/modules.sh; module load conda; conda activate cplex_py310; set -u
python $H/src/bench/satpath/time_task.py "$@"
