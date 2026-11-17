#!/bin/bash
#SBATCH --account=rkhir --partition=cpu --ntasks=1 --cpus-per-task=1 --mem=1900M --time=00:10:00 --exclude=a420 -J bs_val -o /home/hsuhsing/rpopt/build-speed/logs/%x_%A_%a.out -e /home/hsuhsing/rpopt/build-speed/logs/%x_%A_%a.err
# usage: sbatch --array=0-9 val_task.sbatch <bincache-dir>   (<dir>/<profile>/region_hash from build_cached.sh)
# task = (profile, problem): region_hash of the plain-pipeline binary and of the build_cached one must print the same
set -euo pipefail
R=$HOME/rpopt/build-speed
P=( gate release ); N=( pop_004 pop_009 pop_014 masses3_N2 masses3_N3 )
p=${P[$((SLURM_ARRAY_TASK_ID / 5))]}; n=${N[$((SLURM_ARRAY_TASK_ID % 5))]}
f=$HOME/rpopt/gs6/A/ppopt_rs/bench/problems_large/$n.json
export RAYON_NUM_THREADS=1
$R/plain/$p/region_hash mplcp $f > $R/out/val_plain_${p}_$n.txt
$1/$p/region_hash mplcp $f > $R/out/val_new_${p}_$n.txt
# the output also holds timings: compare the hash lines
a=$(grep -E " regions [0-9]+ hash " $R/out/val_plain_${p}_$n.txt); b=$(grep -E " regions [0-9]+ hash " $R/out/val_new_${p}_$n.txt)
[ -n "$a" ] && [ "$a" = "$b" ] && echo "SAME $p $a" || { echo "DIFF $p $n"; exit 1; }
