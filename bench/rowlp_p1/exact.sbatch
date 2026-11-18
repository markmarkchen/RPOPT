#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J rl_exact -o /home/hsuhsing/rpopt/rowlp-p1/logs/%x_%j.out -e /home/hsuhsing/rpopt/rowlp-p1/logs/%x_%j.err
# exact recheck of the captured row LPs (out/dump/*.jsonl): CPLEX with tight tolerances, evaluated in rational arithmetic -> out/dump/exact.jsonl
set -euo pipefail
set +u; source /etc/profile.d/modules.sh; module load conda; conda activate cplex_py310; set -u
H=~/rpopt/rowlp-p1
python $H/scripts/exact_row.py $H/out/dump/*.theta_1e3.jsonl > $H/out/dump/exact.jsonl
