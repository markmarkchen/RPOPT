#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J gs9_time -o /home/hsuhsing/rpopt/gs9/logs/time_%A_%a.out -e /home/hsuhsing/rpopt/gs9/logs/time_%A_%a.err
# usage: BIN=<dir with new alg_time> OLDBIN=<dir with 099a51eb alg_time> sbatch --array=0-N time.sbatch <manifest> [offset]
set -euo pipefail
set +u; source /etc/profile.d/modules.sh; module load conda; conda activate cplex_py310; set -u
R=~/rpopt/gs9
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + ${2:-0} + 1))p" $1)
f=$R/time_out/$1.$4.$5.json
[ -s "$f" ] && { echo skip; exit 0; }
python $R/time_task.py $BIN $1 $2 $3 $4 $5 | cut -c1-300
