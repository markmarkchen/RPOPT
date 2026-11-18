#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1G --time=00:10:00 --exclude=a420 -J rb_time -o /home/hsuhsing/rpopt/bisect-rand/logs/time_%A_%a.out -e /home/hsuhsing/rpopt/bisect-rand/logs/time_%A_%a.err
# usage: sbatch --array=0-N time.sbatch <manifest>; manifest line: <problem path> <reps> <alt>
set -euo pipefail
H=~/rpopt/bisect-rand
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $1)
f=$H/out/time/$(basename $1 .json).$3.json
[ -s "$f" ] && { echo skip; exit 0; }
set +u; source /etc/profile.d/modules.sh; module load conda; conda activate cplex_py310; set -u
python $H/scripts/time_task.py "$@"
