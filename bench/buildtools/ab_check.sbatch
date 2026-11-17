#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J bs_abtime -o /home/hsuhsing/rpopt/build-speed/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/build-speed/logs/%x_%A_%a.err
# usage: sbatch --export=ALL,AB_OUT=<dir> --array=0-N ab_check.sbatch <manifest> ; manifest line: <label> <binA> <binB> <problem.json> <reps> <alt>
set -euo pipefail
set +u; source /etc/profile.d/modules.sh; module load conda; conda activate cplex_py310; set -u
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID+1))p" "$1")
OUT=${AB_OUT:-$HOME/rpopt/build-speed/timeout}
f=$OUT/$1.$(basename $4 .json).$6.json
[ -s "$f" ] && { echo skip; exit 0; }
python $HOME/rpopt/build-speed/ab_task.py $OUT $2 $3 $1 $4 $5 $6
