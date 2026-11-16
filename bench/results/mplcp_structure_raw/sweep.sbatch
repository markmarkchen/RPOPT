#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=04:00:00 -J st_sweep -o /scratch/negishi/hsuhsing/structure_work/logs/%x_%A_%a.out -e /scratch/negishi/hsuhsing/structure_work/logs/%x_%A_%a.err
set -euo pipefail
set +u; source /etc/profile.d/modules.sh; module load conda; conda activate cplex_py310; set -u
S=/scratch/negishi/hsuhsing/structure_work
line=$(sed -n "$((SLURM_ARRAY_TASK_ID+1))p" $MAN)
python $S/sweep_task.py $line | cut -c1-300
