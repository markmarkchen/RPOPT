#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J cs_time -o /home/hsuhsing/rpopt/chain-colmajor/logs/time_%A_%a.out -e /home/hsuhsing/rpopt/chain-colmajor/logs/time_%A_%a.err
# usage: [CHUNK_OFF=k] sbatch --array=0-N time.sbatch <manifest>; manifest line: <problem path> <reps> <alt> <labels>
set -euo pipefail
H=~/rpopt/chain-colmajor
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + ${CHUNK_OFF:-0} + 1))p" $1)
f=$H/out/time/$(basename $1 .json).$3.$(echo $4 | tr '#' b | tr ',' _).json
[ -s "$f" ] && { echo skip; exit 0; }
set +u; source /etc/profile.d/modules.sh; module load conda; conda activate cplex_py310; set -u
python $H/scripts/time_task.py "$@"
