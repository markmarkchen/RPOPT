#!/bin/bash
#SBATCH --job-name=rp_split
#SBATCH -A rkhir
#SBATCH -p cpu
#SBATCH --exclude=a420
#SBATCH --cpus-per-task=1
#SBATCH --mem=1900M
#SBATCH --time=00:10:00
#SBATCH --output=/scratch/negishi/hsuhsing/search-cut/logs/%x_%A_%a.out
#SBATCH --error=/scratch/negishi/hsuhsing/search-cut/logs/%x_%A_%a.err
# usage: sbatch --array=0-N r1p_task.sh <manifest>   lines "<label> <bin tag> <name> <path>"; one cold solve of build_profile (radius_split): facet classes sc_n / sc_ns, rank-1 phases r1
set -euo pipefail
W=/scratch/negishi/hsuhsing/search-cut
set -- $(sed -n "$((SLURM_ARRAY_TASK_ID + 1))p" $W/$1)
label=$1; tag=$2; name=$3; path=$4
out=$W/out_r1p; mkdir -p $out
[ -s $out/$label.$name.json ] && exit 0
echo "node $(hostname -s) load $(cut -d' ' -f1 /proc/loadavg)"
RAYON_NUM_THREADS=1 $W/bin/$tag/rs/build_profile mplcp 1 $path > $out/$label.$name.json.tmp
mv $out/$label.$name.json.tmp $out/$label.$name.json
