#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J mb_test -o /home/hsuhsing/rpopt/masses-build/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/masses-build/logs/%x_%A_%a.err
# usage: sbatch --array=0-1 test.sbatch   task 0 runs mplcp_guard_frac, task 1 mplcp_search_cut (each test binary, --test-threads=1, from the source root)
set -euo pipefail
H=~/rpopt/masses-build
cd $H/src
names=(mplcp_guard_frac mplcp_search_cut)
b=$(ls $H/bin/tests/${names[$SLURM_ARRAY_TASK_ID]}-* | head -1)
RAYON_NUM_THREADS=1 $b --test-threads=1 2>&1 | tail -8
