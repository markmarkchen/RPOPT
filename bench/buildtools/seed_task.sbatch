#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1G --time=00:10:00 --exclude=a420 -J bs_seed -o /home/hsuhsing/rpopt/build-speed/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/build-speed/logs/%x_%A_%a.err
# usage: sbatch --array=0-4 seed_task.sbatch <region_hash from the pipeline (snapshot seed)> <region_hash from a BC_NO_SNAPSHOT=1 build>
# task = problem: both region_hash binaries must print the same "regions N hash H" line, and the alg_time binaries next to them
# (same directory) the same region count
set -euo pipefail
N=( pop_004 pop_009 pop_014 masses3_N2 masses3_N3 )
n=${N[$SLURM_ARRAY_TASK_ID]}
f=$HOME/rpopt/gs6/A/ppopt_rs/bench/problems_large/$n.json
export RAYON_NUM_THREADS=1
a=$("$1" mplcp "$f" | grep -E " regions [0-9]+ hash ")
b=$("$2" mplcp "$f" | grep -E " regions [0-9]+ hash ")
c=$("$(dirname "$1")/alg_time" mplcp 1 "$f" | awk '{print $3}'); d=$("$(dirname "$2")/alg_time" mplcp 1 "$f" | awk '{print $3}')
[ -n "$a" ] && [ "$a" = "$b" ] && [ -n "$c" ] && [ "$c" = "$d" ] && echo "SAME $n $a alg_time regions $c" || { echo "DIFF $n: [$a] [$b] [$c] [$d]"; exit 1; }
