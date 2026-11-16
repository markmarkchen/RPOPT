#!/bin/bash
#SBATCH --job-name=r1c_time
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --cpus-per-task=1
#SBATCH --mem=1G
#SBATCH --time=00:40:00
#SBATCH --output=/home/hsuhsing/rpopt/rank1cost/logs/%x_%A_%a.out
# usage: sbatch --array=0-N time_task.sbatch <manifest> <outdir-name>   lines: "<name> <path> <alt> <masks>"
# one task = one (problem, alternation); r1c_pair shuffles the masks and the A/A copy of the first mask inside the task
set -euo pipefail
R=$HOME/rpopt/rank1cost
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" "$1") "$2"
name=$1; path=$2; alt=$3; masks=$4; od=$5
out=$R/out/$od
mkdir -p "$out"
o=$out/${name}_$alt.json
[ -s "$o" ] && exit 0
res=$(RAYON_NUM_THREADS=1 "$R/bins/new-release/r1c_pair" "$path" "$alt" "$masks")
echo "{\"node\":\"$(hostname -s)\",\"alt\":$alt,\"res\":$res}" > "$o.tmp"
mv "$o.tmp" "$o"
