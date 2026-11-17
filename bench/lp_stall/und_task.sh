#!/bin/bash
#SBATCH --job-name=ls_und
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=00:10:00
#SBATCH --exclude=a420
#SBATCH --output=/scratch/negishi/hsuhsing/lp-stall/logs/%x_%A_%a.out
#SBATCH --error=/scratch/negishi/hsuhsing/lp-stall/logs/%x_%A_%a.err
# usage: sbatch --array=0-N und_task.sh <manifest>   lines "<tag main|new> <alg> <problem path>"; one solve (release), prints regions and undecided_count
set -euo pipefail
W=/scratch/negishi/hsuhsing/lp-stall
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID+1))p" $W/$1)
tag=$1; alg=$2; path=$3
out=$W/out_und; mkdir -p $out
RAYON_NUM_THREADS=1 $W/bin/$tag/release/lp_und $alg $path > $out/$tag.$alg.$(basename $path .json).txt
